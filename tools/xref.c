// tools/xref.c — which code references this address?
//
// Every offset this tree hardcodes (the input action table in
// crates/victory-loader/src/vehicle.rs, the bench routes, the keyboard
// events) rests on an RVA someone found by hand. Finding the *code* that
// uses an RVA is the expensive half: disassembling a 100 MB .text and
// grepping the comments takes minutes and silently finds nothing when the
// address is typed as an RVA where the disassembler prints a VA.
//
// This scans the image directly. x86-64 RIP-relative operands end with a
// 32-bit displacement, and the target is `end_of_instruction + disp`. So for
// every byte offset, take the next dword as a candidate displacement, assume
// the instruction ends after it, and ask whether the result lands in the
// window you care about. A 4-byte window out of 2^32 makes false positives
// rare enough to check by eye, and a full pass over .text takes about a
// second.
//
// It parses the PE headers itself (no pefile, no capstone, no radare2).
//
// Build:
//     cc -O2 -o xref tools/xref.c
//
// Use:
//     ./xref game_scarlett_master.exe 0xab77bd8           # one dword
//     ./xref game_scarlett_master.exe 0x146191058 0x600  # a window
//     ./xref game.exe 0x14ab77bd8                         # a VA works too
//
// Each hit prints the address the disassembler will show, the four bytes of
// context before the displacement, and the target it resolved to. Confirm a
// candidate by disassembling a window around it:
//
//     llvm-objdump -d --no-show-raw-insn --start-address=HIT-16 --stop-address=HIT+16
//
// The context bytes are there for exactly that: the real instruction's
// opcode and REX prefix sit in them, and a candidate whose context is not a
// plausible `lea`/`mov` with a memory operand is noise.
//
// 64-bit PE only; 32-bit images use absolute addressing and need no
// displacement arithmetic.
//
// Exit status: 0 when at least one hit was printed, 1 when none were, 2 on
// bad usage or an unreadable image. Nothing else in this tree depends on it,
// but a shell script that greps its output will read that correctly.

#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <fcntl.h>
#include <unistd.h>

static uint32_t rd32(const uint8_t *p) {
    uint32_t v;
    memcpy(&v, p, sizeof v);
    return v;
}

struct section {
    char name[9];
    uint32_t rva;
    uint32_t vsize;
    uint32_t raw_off;
    uint32_t raw_size;
};

static void usage(FILE *out) {
    fprintf(out,
            "usage: xref <image.exe> <rva|va> [span]\n"
            "\n"
            "  span   extra bytes after the target to include (default 0)\n"
            "  rva    image-relative address, as the disassembler prints in\n"
            "         `.text+0x...`\n"
            "  va     a full virtual address (>= the image base) is accepted\n"
            "         and reduced to its RVA\n");
}

int main(int argc, char **argv) {
    if (argc >= 2 && (strcmp(argv[1], "-h") == 0 || strcmp(argv[1], "--help") == 0)) {
        usage(stdout);
        return 0;
    }
    if (argc < 3) {
        usage(stderr);
        return 2;
    }

    const char *path = argv[1];
    uint64_t target = strtoull(argv[2], NULL, 0);
    uint64_t span = (argc > 3) ? strtoull(argv[3], NULL, 0) : 0;

    int fd = open(path, O_RDONLY);
    if (fd < 0) {
        fprintf(stderr, "xref: %s: %s\n", path, strerror(errno));
        return 2;
    }
    struct stat st;
    if (fstat(fd, &st) != 0 || st.st_size < 0x100) {
        fprintf(stderr, "xref: %s: not a readable image\n", path);
        close(fd);
        return 2;
    }
    size_t size = (size_t)st.st_size;
    const uint8_t *map = mmap(NULL, size, PROT_READ, MAP_PRIVATE, fd, 0);
    if (map == MAP_FAILED) {
        fprintf(stderr, "xref: %s: %s\n", path, strerror(errno));
        close(fd);
        return 2;
    }

    if (size < 0x40 || map[0] != 'M' || map[1] != 'Z') {
        fprintf(stderr, "xref: %s: no MZ header\n", path);
        return 2;
    }
    const uint32_t lfanew = rd32(map + 0x3c);
    if ((size_t)lfanew + 0x18 > size || memcmp(map + lfanew, "PE\0\0", 4) != 0) {
        fprintf(stderr, "xref: %s: no PE header\n", path);
        return 2;
    }

    const uint8_t *coff = map + lfanew + 4;
    const uint16_t nsec = (uint16_t)(coff[2] | (coff[3] << 8));
    const uint16_t opt_size = (uint16_t)(coff[16] | (coff[17] << 8));
    const uint8_t *opt = coff + 20;
    if ((size_t)(opt - map) + opt_size > size) {
        fprintf(stderr, "xref: %s: truncated optional header\n", path);
        return 2;
    }
    const uint16_t magic = (uint16_t)(opt[0] | (opt[1] << 8));
    uint64_t base;
    if (magic == 0x20b) {
        base = (uint64_t)rd32(opt + 24) | ((uint64_t)rd32(opt + 28) << 32);
    } else if (magic == 0x10b) {
        base = rd32(opt + 28);
    } else {
        fprintf(stderr, "xref: %s: unknown optional header magic 0x%x\n", path, magic);
        return 2;
    }
    if (base == 0)
        base = 0x140000000ull; // a stripped header: the usual default

    const uint8_t *sec_tab = opt + opt_size;
    if ((size_t)(sec_tab - map) + (size_t)nsec * 40 > size) {
        fprintf(stderr, "xref: %s: truncated section table\n", path);
        return 2;
    }

    struct section text;
    int have_text = 0;
    for (uint16_t i = 0; i < nsec; i++) {
        const uint8_t *s = sec_tab + (size_t)i * 40;
        struct section sec;
        memcpy(sec.name, s, 8);
        sec.name[8] = '\0';
        sec.vsize = rd32(s + 8);
        sec.rva = rd32(s + 12);
        sec.raw_size = rd32(s + 16);
        sec.raw_off = rd32(s + 20);
        if (!have_text && strcmp(sec.name, ".text") == 0) {
            text = sec;
            have_text = 1;
        }
    }
    if (!have_text) {
        fprintf(stderr, "xref: %s: no .text section\n", path);
        return 2;
    }
    // The raw extent is what we can actually read; the virtual extent may be
    // padded past it.
    uint64_t text_bytes = text.raw_size;
    if ((uint64_t)text.raw_off + text_bytes > size)
        text_bytes = size - text.raw_off;
    if (text.vsize && text_bytes > text.vsize)
        text_bytes = text.vsize;

    // An address that cannot be an RVA is a VA: the image base is far above
    // any .text size.
    if (target >= base && target - base < (1ull << 32))
        target -= base;

    const uint64_t lo = target;
    const uint64_t hi = target + span;
    if (lo > 0xffffffffull || hi > 0xffffffffull) {
        fprintf(stderr, "xref: target 0x%llx is outside the 32-bit RVA space\n",
                (unsigned long long)lo);
        return 2;
    }

    // Section boundaries are a cap: a resolved target in a section we do not
    // have is still worth printing, so only reject absurd values.
    const uint8_t *code = map + text.raw_off;
    uint64_t hits = 0;
    for (uint64_t i = 0; i + 4 <= text_bytes; i++) {
        // end of the instruction whose displacement starts here
        const uint32_t end_rva = (uint32_t)(text.rva + i + 4);
        const uint32_t disp = rd32(code + i);
        const uint32_t resolved = end_rva + disp;
        if (resolved < lo || resolved > hi)
            continue;

        const uint64_t end_va = base + end_rva;
        printf("0x%llx  -> 0x%llx   ctx:", (unsigned long long)end_va,
               (unsigned long long)(base + resolved));
        for (int b = 12; b >= 1; b--) {
            if (i >= (uint64_t)b)
                printf(" %02x", code[i - (uint64_t)b]);
            else
                printf("   ");
        }
        printf("  [%02x %02x %02x %02x]\n", code[i], code[i + 1], code[i + 2], code[i + 3]);
        hits++;
    }

    fprintf(stderr,
            "xref: %llu hit%s in %s (.text rva 0x%x, %llu bytes, base 0x%llx)\n",
            (unsigned long long)hits, hits == 1 ? "" : "s", path, text.rva,
            (unsigned long long)text_bytes, (unsigned long long)base);
    munmap((void *)map, size);
    close(fd);
    return hits ? 0 : 1;
}

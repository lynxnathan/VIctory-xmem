/*
 * Test the patched RADV unified-memory page API the way VIctory uses it, with
 * no game and no Wine: create a pool of pages, move them to the card and back,
 * and check the bytes every time. It is the regression test for the page-move
 * path (SET_PLACEMENT today, frame swap next): a move that loses, duplicates or
 * reorders a page fails here in a second instead of in a run.
 *
 * Build and run: tools/um-probe/run.sh
 */
#include <pthread.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <vulkan/vulkan.h>

#define ALIAS_STYPE ((VkStructureType)1000999001)
#define ALIAS_PAGED 0x08000000u
#define ALIAS_PLACE 0x04000000u
#define ALIAS_CARD 0x02000000u
#define ALIAS_HIDDEN 0x40000000u

typedef struct VkMemoryAliasInfo {
   VkStructureType sType;
   const void *pNext;
   void *pAddress;
   VkDeviceSize size;
   uint32_t protection;
} VkMemoryAliasInfo;

#define PAGE (64u * 1024u)
#define PAGES 32u
#define POOL_BYTES (PAGE * PAGES)

static PFN_vkMapMemory2 map2;
static PFN_vkUnmapMemory2 unmap2;
static VkDevice device;
static VkDeviceMemory anchor;
static int failures;

static void check(int ok, const char *what)
{
   if (!ok) {
      fprintf(stderr, "FAIL: %s\n", what);
      failures++;
   }
}

/* A pool's pages, as VIctory creates one: Map2 over the anchor's memory with the
 * pool alias, size = the pages wanted; the returned pointer is the window. */
static void *pool_open(VkDeviceMemory memory, uint64_t bytes, int card)
{
   VkMemoryAliasInfo alias = {ALIAS_STYPE, NULL, NULL, 0, ALIAS_PAGED | (card ? ALIAS_CARD : 0)};
   VkMemoryMapInfo info = {VK_STRUCTURE_TYPE_MEMORY_MAP_INFO, &alias, 0, memory, PAGE, bytes};
   void *window = NULL;

   if (map2(device, &info, &window) != VK_SUCCESS || !window) {
      fprintf(stderr, "pool_open(%llu bytes, card=%d) failed\n", (unsigned long long)bytes, card);
      return NULL;
   }
   return window;
}

static void pool_close(VkDeviceMemory memory, void *window)
{
   VkMemoryAliasInfo alias = {ALIAS_STYPE, NULL, window, 0, ALIAS_PAGED};
   VkMemoryUnmapInfo info = {VK_STRUCTURE_TYPE_MEMORY_UNMAP_INFO, &alias, 0, memory};
   unmap2(device, &info);
}

/* The page moves VIctory asks for: PLACE with the pool's window in the alias's
 * size. HIDDEN is the deferred form (kick separately); the probe moves at once. */
static int move(VkDeviceMemory memory, void *window, uint64_t offset, uint64_t size, int card)
{
   VkMemoryAliasInfo alias = {ALIAS_STYPE, NULL, NULL, (VkDeviceSize)(uintptr_t)window,
                              ALIAS_PLACE | (card ? ALIAS_CARD : 0)};
   VkMemoryMapInfo info = {VK_STRUCTURE_TYPE_MEMORY_MAP_INFO, &alias, 0, memory, offset, size};
   void *out = NULL;

   return map2(device, &info, &out) == VK_SUCCESS;
}

static void fill(void *window, unsigned seed)
{
   uint32_t *w = window;

   for (unsigned i = 0; i < POOL_BYTES / 4; i++)
      w[i] = seed * 0x9e3779b9u + i * 0x85ebca6bu + (i >> 5);
}

static int verify(const void *window, unsigned seed, const char *when)
{
   const uint32_t *w = window;

   for (unsigned i = 0; i < POOL_BYTES / 4; i++) {
      const uint32_t want = seed * 0x9e3779b9u + i * 0x85ebca6bu + (i >> 5);
      if (w[i] != want) {
         fprintf(stderr, "FAIL: %s: word %u of %u is %08x, wanted %08x\n", when, i, POOL_BYTES / 4, w[i], want);
         return 0;
      }
   }
   return 1;
}

struct mover {
   VkDeviceMemory memory;
   void *window;
   int iterations;
};

static void *mover(void *arg)
{
   struct mover *m = arg;

   for (int i = 0; i < m->iterations; i++) {
      for (unsigned p = 1; p < PAGES; p++)
         check(move(m->memory, m->window, (uint64_t)p * PAGE, PAGE, 1), "concurrent move up");
      for (unsigned p = 1; p < PAGES; p++)
         check(move(m->memory, m->window, (uint64_t)p * PAGE, PAGE, 0), "concurrent move down");
   }
   return NULL;
}

int main(void)
{
   VkApplicationInfo app = {VK_STRUCTURE_TYPE_APPLICATION_INFO, NULL, "victory-um-probe", 1, NULL, 0,
                            VK_API_VERSION_1_4};
   VkInstanceCreateInfo ici = {VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO, NULL, 0, &app, 0, NULL, 0, NULL};
   VkInstance instance;
   VkPhysicalDevice phys[8];
   uint32_t count = 8;
   VkPhysicalDeviceProperties props;
   VkPhysicalDevice chosen = VK_NULL_HANDLE;

   if (vkCreateInstance(&ici, NULL, &instance) != VK_SUCCESS) {
      fprintf(stderr, "no Vulkan instance\n");
      return 1;
   }
   vkEnumeratePhysicalDevices(instance, &count, phys);
   for (uint32_t i = 0; i < count; i++) {
      vkGetPhysicalDeviceProperties(phys[i], &props);
      if (props.vendorID == 0x1002) {
         chosen = phys[i];
         break;
      }
   }
   if (chosen == VK_NULL_HANDLE) {
      fprintf(stderr, "no AMD physical device\n");
      return 1;
   }
   printf("device: %s\n", props.deviceName);

   uint32_t families = 0;
   vkGetPhysicalDeviceQueueFamilyProperties(chosen, &families, NULL);
   VkQueueFamilyProperties *fams = calloc(families, sizeof(*fams));
   vkGetPhysicalDeviceQueueFamilyProperties(chosen, &families, fams);
   uint32_t family = UINT32_MAX;
   for (uint32_t i = 0; i < families; i++)
      if (fams[i].queueFlags & (VK_QUEUE_GRAPHICS_BIT | VK_QUEUE_COMPUTE_BIT)) {
         family = i;
         break;
      }
   if (family == UINT32_MAX) {
      fprintf(stderr, "no graphics/compute queue\n");
      return 1;
   }

   const float priority = 1.0f;
   VkDeviceQueueCreateInfo qci = {VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO, NULL, 0, family, 1, &priority};
   VkDeviceCreateInfo dci = {VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO, NULL, 0, 1, &qci, 0, NULL, 0, NULL, NULL};
   if (vkCreateDevice(chosen, &dci, NULL, &device) != VK_SUCCESS) {
      fprintf(stderr, "no device\n");
      return 1;
   }
   map2 = (PFN_vkMapMemory2)vkGetDeviceProcAddr(device, "vkMapMemory2");
   unmap2 = (PFN_vkUnmapMemory2)vkGetDeviceProcAddr(device, "vkUnmapMemory2");
   if (!map2 || !unmap2) {
      fprintf(stderr, "no vkMapMemory2/vkUnmapMemory2\n");
      return 1;
   }

   VkPhysicalDeviceMemoryProperties mp;
   vkGetPhysicalDeviceMemoryProperties(chosen, &mp);
   uint32_t type = UINT32_MAX;
   for (uint32_t i = 0; i < mp.memoryTypeCount; i++) {
      const VkMemoryPropertyFlags f = mp.memoryTypes[i].propertyFlags;
      if ((f & (VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT)) ==
              (VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT) &&
          !(f & VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT)) {
         type = i;
         break;
      }
   }
   if (type == UINT32_MAX) {
      fprintf(stderr, "no host-visible, non-device-local memory type\n");
      return 1;
   }
   VkMemoryAllocateInfo mai = {VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO, NULL, PAGE, type};
   if (vkAllocateMemory(device, &mai, NULL, &anchor) != VK_SUCCESS) {
      fprintf(stderr, "no anchor memory\n");
      return 1;
   }

   void *window = pool_open(anchor, POOL_BYTES, 1);
   check(window != NULL, "a pool of pages on the card opens");
   if (!window)
      return 1;

   /* The bytes survive up and down, over many moves. Each iteration writes a new
    * pattern, so a stale frame reused before its copy lands is caught. */
   for (unsigned it = 0; it < 200; it++) {
      fill(window, it);
      check(verify(window, it, "pool window after a write"), "the window reads what the CPU wrote");
      check(move(anchor, window, 0, POOL_BYTES, 1), "move the pool up");
      check(verify(window, it, "window after move up"), "the bytes survive the move up");
      check(move(anchor, window, 0, POOL_BYTES, 0), "move the pool down");
      check(verify(window, it, "window after move down"), "the bytes survive the move down");
   }

   /* A page being moved does not disturb another page of the pool. */
   fill(window, 0xbeef);
   struct mover m = {anchor, window, 25};
   pthread_t th;
   pthread_create(&th, NULL, mover, &m);
   for (int i = 0; i < 4000; i++)
      check(((const uint32_t *)window)[0] == 0xbeef * 0x9e3779b9u, "page 0 while other pages move");
   pthread_join(th, NULL);
   check(verify(window, 0xbeef, "window after concurrent moves"), "the untouched page kept its bytes");

   pool_close(anchor, window);
   vkFreeMemory(device, anchor, NULL);
   vkDestroyDevice(device, NULL);
   vkDestroyInstance(instance, NULL);

   if (failures) {
      fprintf(stderr, "%d failure(s)\n", failures);
      return 1;
   }
   printf("PASS: pages move up and down 200 times, another page unmoved, bytes intact\n");
   return 0;
}

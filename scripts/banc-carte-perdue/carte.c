/* Un `libvulkan.so.1` de banc : il passe tout au vrai, jusqu'à ce que le fichier nommé par
 * `BANC_CARTE_PERDUE` existe. La carte répond alors comme après un pilote remplacé, une veille
 * ou un bureau à distance : `VK_ERROR_DEVICE_LOST`. Voir `verifier.py`, à côté. */
#include <dlfcn.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <vulkan/vulkan.h>

static PFN_vkGetDeviceProcAddr vrai_appel;
static PFN_vkQueueSubmit vrai_envoi;
static PFN_vkCreateBuffer vrai_tampon;
static PFN_vkAllocateMemory vraie_memoire;

static int perdue(void) {
    const char *temoin = getenv("BANC_CARTE_PERDUE");
    return temoin && access(temoin, F_OK) == 0;
}

static PFN_vkGetInstanceProcAddr vrai(void) {
    static PFN_vkGetInstanceProcAddr appel;
    if (!appel) {
        void *pilote = dlopen(getenv("BANC_VRAI_VULKAN"), RTLD_NOW | RTLD_LOCAL);
        if (!pilote) abort();
        appel = (PFN_vkGetInstanceProcAddr)dlsym(pilote, "vkGetInstanceProcAddr");
    }
    return appel;
}

static VkResult envoi(VkQueue q, uint32_t n, const VkSubmitInfo *i, VkFence f) {
    return perdue() ? VK_ERROR_DEVICE_LOST : vrai_envoi(q, n, i, f);
}

static VkResult tampon(VkDevice d, const VkBufferCreateInfo *i, const VkAllocationCallbacks *a,
                       VkBuffer *b) {
    return perdue() ? VK_ERROR_DEVICE_LOST : vrai_tampon(d, i, a, b);
}

static VkResult memoire(VkDevice d, const VkMemoryAllocateInfo *i, const VkAllocationCallbacks *a,
                        VkDeviceMemory *m) {
    return perdue() ? VK_ERROR_DEVICE_LOST : vraie_memoire(d, i, a, m);
}

static PFN_vkVoidFunction appel(VkDevice d, const char *nom) {
    PFN_vkVoidFunction f = vrai_appel(d, nom);
    if (f && !strcmp(nom, "vkQueueSubmit")) {
        vrai_envoi = (PFN_vkQueueSubmit)f;
        return (PFN_vkVoidFunction)envoi;
    }
    if (f && !strcmp(nom, "vkCreateBuffer")) {
        vrai_tampon = (PFN_vkCreateBuffer)f;
        return (PFN_vkVoidFunction)tampon;
    }
    if (f && !strcmp(nom, "vkAllocateMemory")) {
        vraie_memoire = (PFN_vkAllocateMemory)f;
        return (PFN_vkVoidFunction)memoire;
    }
    return f;
}

__attribute__((visibility("default"))) PFN_vkVoidFunction vkGetInstanceProcAddr(VkInstance i,
                                                                                 const char *nom) {
    if (!strcmp(nom, "vkGetInstanceProcAddr")) return (PFN_vkVoidFunction)vkGetInstanceProcAddr;
    PFN_vkVoidFunction f = vrai()(i, nom);
    if (f && !strcmp(nom, "vkGetDeviceProcAddr")) {
        vrai_appel = (PFN_vkGetDeviceProcAddr)f;
        return (PFN_vkVoidFunction)appel;
    }
    return f;
}

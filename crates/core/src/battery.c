#include <IOKit/ps/IOPowerSources.h>
#include <IOKit/ps/IOPSKeys.h>
#include <stdint.h>

static int capacity(CFDictionaryRef d, CFStringRef key) {
    CFNumberRef n = CFDictionaryGetValue(d, key);
    int value = 0;
    if (n && CFGetTypeID(n) == CFNumberGetTypeID())
        CFNumberGetValue(n, kCFNumberIntType, &value);
    return value;
}

// Read the internal battery only. An external UPS is a separate power source.
int cw_battery(uint8_t *percent, uint8_t *on_battery) {
    CFTypeRef info = IOPSCopyPowerSourcesInfo();
    if (!info) return 0;
    CFArrayRef all = IOPSCopyPowerSourcesList(info);
    int ok = 0;
    for (CFIndex i = 0; all && i < CFArrayGetCount(all); i++) {
        CFDictionaryRef d = IOPSGetPowerSourceDescription(info, CFArrayGetValueAtIndex(all, i));
        if (!d) continue;
        CFStringRef kind = CFDictionaryGetValue(d, CFSTR(kIOPSTypeKey));
        CFStringRef state = CFDictionaryGetValue(d, CFSTR(kIOPSPowerSourceStateKey));
        if (!kind || !CFEqual(kind, CFSTR(kIOPSInternalBatteryType)) || !state) continue;
        int max = capacity(d, CFSTR(kIOPSMaxCapacityKey));
        int now = capacity(d, CFSTR(kIOPSCurrentCapacityKey));
        if (max <= 0 || now < 0 || now > max || !CFDictionaryContainsKey(d, CFSTR(kIOPSCurrentCapacityKey))) continue;
        *percent = ((int64_t)now * 100 + max / 2) / max;
        *on_battery = CFEqual(state, CFSTR(kIOPSBatteryPowerValue));
        ok = 1;
        break;
    }
    if (all) CFRelease(all);
    CFRelease(info);
    return ok;
}

// Translate at render time so a language switch also updates an open alert.
// Raw OS errors may contain local paths. Keep those out of the compact panel.
const messages: Record<string, [string, string]> = {
  "Invalid PID": [
    "Geçerli bir işlem numarası gir.",
    "Enter a valid process ID.",
  ],
  "Cannot watch the Coffeewake engine": [
    "Coffeewake kendi motorunu takip edemez.",
    "Coffeewake cannot track its own engine.",
  ],
  "Invalid foreground watch": [
    "Ön plan takibi başlatılamadı.",
    "Could not start foreground tracking.",
  ],
  "Expected an absolute executable path": [
    "Uygulamanın tam dosya yolunu seç.",
    "Select the full path to the application.",
  ],
  "Rule not found": [
    "Kural bulunamadı. Listeyi yenile.",
    "Rule not found. Refresh the list.",
  ],
  "Connect power or disable plugged-in-only mode": [
    "Şarja bağla veya yalnızca şarjdayken çalışma ayarını kapat.",
    "Connect power or turn off plugged-in-only mode.",
  ],
  "No pending battery warning": [
    "Pil uyarısı sona erdi.",
    "The battery warning has ended.",
  ],
  "No timed session": ["Etkin zamanlayıcı yok.", "No timer is running."],
  "Duration must be positive": [
    "Sıfırdan büyük bir süre gir.",
    "Enter a duration greater than zero.",
  ],
  "Duration too long": ["Daha kısa bir süre gir.", "Enter a shorter duration."],
  "Invalid preset": ["Geçerli bir hazır süre seç.", "Choose a valid preset."],
  "Invalid preferences": [
    "Ayar değerlerini kontrol et.",
    "Check the settings values.",
  ],
  "Settings too large": [
    "Ayarlar çok büyük. Kural sayısını azalt.",
    "Settings are too large. Remove some rules.",
  ],
  "Settings changed": [
    "Ayarlar değişti. Yeniden dene.",
    "Settings changed. Try again.",
  ],
  "Settings are valid": [
    "Ayarlar geçerli. Yedeklemeye gerek yok.",
    "Settings are valid. No recovery needed.",
  ],
  "Missing config directory": [
    "Ayarlar klasörü bulunamadı.",
    "Settings folder not found.",
  ],
  "Coffeewake engine busy": [
    "Motor meşgul. Biraz bekleyip tekrar dene.",
    "The engine is busy. Wait a moment and try again.",
  ],
  "Cannot start Coffeewake engine": [
    "Coffeewake motoru başlatılamadı.",
    "The Coffeewake engine could not start.",
  ],
  "Cannot reach Coffeewake engine": [
    "Coffeewake motoruna ulaşılamadı. Yeniden dene.",
    "Cannot reach the Coffeewake engine. Try again.",
  ],
  "Incomplete Coffeewake message": [
    "Motor yanıtı eksik. Yeniden dene.",
    "Incomplete engine response. Try again.",
  ],
  "Coffeewake message too large": [
    "Motor yanıtı boyut sınırını aştı.",
    "Engine response is too large.",
  ],
  "Coffeewake request too large": [
    "İstek boyut sınırını aştı.",
    "Request is too large.",
  ],
  "CLI changed during update": [
    "CLI dosyası değişti. Güncelleme durduruldu.",
    "The CLI file changed. Update stopped.",
  ],
  "Not a regular shell profile": [
    "Kabuk profili normal bir dosya olmadığı için değiştirilmedi.",
    "Shell profile was left unchanged because it is not a regular file.",
  ],
  "Invalid PATH": [
    "PATH için geçerli bir klasör seç.",
    "Choose a valid folder for PATH.",
  ],
  "Unexpected PATH type": [
    "PATH biçimi tanınmadı. Değişiklik yapılmadı.",
    "Unexpected PATH format. No changes made.",
  ],
  "No local data directory": [
    "Yerel veri klasörü bulunamadı.",
    "Local data folder not found.",
  ],
  "No home directory": [
    "Kullanıcı klasörü bulunamadı.",
    "Home folder not found.",
  ],
  conflict: [
    "Bu kısayol kullanımda. Başka bir kombinasyon dene.",
    "Shortcut in use. Try another combination.",
  ],
  shortcut: ["Geçerli bir kısayol seç.", "Choose a valid shortcut."],
  modifier: [
    "Ctrl, Alt veya sistem tuşuyla harf, rakam ya da F1–F12 kullan.",
    "Use Ctrl, Alt or the system key with a letter, number or F1–F12.",
  ],
  startup: [
    "Başlangıç ayarı değiştirilemedi.",
    "Could not change launch at login.",
  ],
  notification: [
    "Bildirim gönderilemedi. Sistem izinlerini kontrol et.",
    "Could not send a notification. Check system permissions.",
  ],
  power: [
    "Sistem uyku ayarları uygulanamadı.",
    "Could not apply system sleep settings.",
  ],
  permission: [
    "Erişim reddedildi. Dosya izinlerini kontrol et.",
    "Access denied. Check file permissions.",
  ],
  failed: [
    "İşlem tamamlanamadı. Yeniden dene.",
    "Could not complete the operation. Try again.",
  ],
};
export function errorMessage(raw: string, tr: boolean) {
  const index = tr ? 0 : 1;
  const pid = /^Process (\d+) not found$/.exec(raw)?.[1];
  if (pid)
    return tr
      ? `PID ${pid} bulunamadı. İşlem kapanmış olabilir.`
      : `PID ${pid} not found. The process may have exited.`;
  let key = raw;
  if (raw.startsWith("Cannot save settings:"))
    return tr ? "Ayarlar kaydedilemedi." : "Settings could not be saved.";
  if (raw.startsWith("Cannot start Coffeewake engine:"))
    return messages["Cannot start Coffeewake engine"][index];
  if (/^IOKit error|^Windows refused/.test(raw)) key = "power";
  if (/permission denied|access is denied|operation not permitted/i.test(raw))
    key = "permission";
  if (
    [
      "invalid shortcut",
      "missing modifier",
      "invalid action",
      "Invalid shortcut index",
    ].includes(raw)
  )
    key = "shortcut";
  return (Object.hasOwn(messages, key) ? messages[key] : messages.failed)[
    index
  ];
}

export function diagnosticCode(raw: string) {
  if (raw.startsWith("Cannot start Coffeewake engine")) return 1001;
  if (/Cannot reach Coffeewake engine|timed out/i.test(raw)) return 1002;
  if (raw.includes("engine busy")) return 1004;
  if (/Incomplete Coffeewake|pipe|connection/i.test(raw)) return 1003;
  if (/^IOKit|^Windows refused/.test(raw)) return 2001;
  if (/settings|preferences|config directory|startup/i.test(raw)) return 3001;
  if (raw === "notification") return 4001;
  if (/conflict|shortcut|modifier/i.test(raw)) return 5001;
  return 9001;
}

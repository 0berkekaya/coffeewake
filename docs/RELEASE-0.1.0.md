# Coffeewake 0.1.0 · Preview / Ön sürüm

## English

**Local release draft.** This preview brings the desktop panel and both terminal commands together. Keep your computer awake during a build, a long export or a timed session. Let the display sleep independently.

### Choose a package

| Platform | File | How to use |
| --- | --- | --- |
| Apple Silicon | `Coffeewake-0.1.0-macOS-arm64.dmg` | Drag the app to Applications and open it there. |
| Apple Silicon | `Coffeewake-macOS-arm64.zip` | Extract the app and standalone CLI tools. |
| Windows x64 | `Coffeewake-0.1.0-Windows-x64-Setup.exe` | Install for the current user and open from Start. |
| Windows x64 | `Coffeewake-Windows-x64.zip` | Extract the entire folder and launch `coffeewake-desktop.exe`. Keep the DLL beside it. |

Exit the previous copy before switching builds. Finish active tasks first. Use **Settings → CLI** to install or update `cw` and `coffeewake`. Adding the tools to PATH is optional. Open a new terminal after changing PATH.

### What to try

- Click the menu bar or tray icon to start a timer. Change the four presets or enter custom minutes. Right-click for quick actions.
- Track a PID once or save a persistent app rule. The desktop must be open to scan for recurring apps.
- Run `cw 15m` for a background timer. Use `cw run -- npm run build` to follow a build, or `cw run --foreground -- npm run build` to release this watch when the CLI exits. The process itself follows normal terminal behavior.
- Try `cw auto list` and `cw auto delay 5m`. Use `cw stop --all` to release all Coffeewake holds without closing watched apps.
- Select English or Turkish, change the font, assign shortcuts and adjust notifications. Battery protection defaults to 20%. A desktop warning gives 60 seconds to stop or take one 10-minute extension.

### Preview limitations

The Mac package is signed locally and has no Apple notarization. The Windows files are unsigned and require Microsoft Edge WebView2 Runtime. Windows binaries were cross-compiled and checked as archives. Installation and runtime testing on a Windows machine remain open. Operating systems may block these files. This preview does not override lid closure or explicit sleep.

Settings and rules stay local. There is no usage analytics. The optional daily version check contacts GitHub Releases and does not install updates. A public stable release must exist before the checker can offer it. Select **General** to disable automatic checks.

When reporting a problem, include the package name, OS version, reproduction steps and expected result. Remove personal paths and sensitive output. Report security issues privately.

---

## Türkçe

**Yerel yayın taslağı.** Bu ön sürüm, masaüstü paneliyle iki terminal komutunu bir araya getiriyor. Derleme, uzun bir dışa aktarma işlemi veya seçtiğin süre boyunca bilgisayarını uyanık tutabilirsin. Ekranın bağımsız olarak kapanmasına izin verebilirsin.

### Paket seçimi

| Platform | Dosya | Kullanım |
| --- | --- | --- |
| Apple Silicon | `Coffeewake-0.1.0-macOS-arm64.dmg` | Uygulamayı Uygulamalar klasörüne sürükle ve oradan aç. |
| Apple Silicon | `Coffeewake-macOS-arm64.zip` | Uygulamayı ve bağımsız CLI araçlarını çıkar. |
| Windows x64 | `Coffeewake-0.1.0-Windows-x64-Setup.exe` | Geçerli kullanıcı için yükle ve Başlat menüsünden aç. |
| Windows x64 | `Coffeewake-Windows-x64.zip` | Klasörün tamamını çıkar. DLL dosyasını aynı klasörde tut ve `coffeewake-desktop.exe` dosyasını çalıştır. |

Sürüm değiştirmeden önce etkin görevleri tamamla ve önceki uygulamadan çık. `cw` ve `coffeewake` komutlarını **Ayarlar → CLI** bölümünden yükle veya güncelle. PATH’e eklemek isteğe bağlıdır. PATH’i değiştirdiğinde yeni bir terminal aç.

### Deneyebileceğin özellikler

- Menü çubuğu veya tepsi simgesinden zamanlayıcı başlat. Dört hazır süreyi değiştir veya dakika gir. Hızlı işlemler için sağ tıkla.
- Bir PID’yi tek seferlik izle veya kalıcı uygulama kuralı kaydet. Kalıcı kuralların taranması için masaüstü uygulaması açık kalmalı.
- Arka plan sayacı için `cw 15m`, derlemeyi izlemek için `cw run -- npm run build` kullan. `cw run --foreground -- npm run build` ile CLI kapanınca yalnız bu takip sona erer. Başlatılan işlem terminalin normal davranışını korur.
- `cw auto list` ve `cw auto delay 5m` komutlarını dene. Takip edilen uygulamaları kapatmadan tüm Coffeewake engellerini kaldırmak için `cw stop --all` kullan.
- Türkçe veya İngilizce arayüzü seç, yazı tipini değiştir, kısayolları ve bildirimleri ayarla. Pil koruması varsayılan olarak %20’de devreye girer. Masaüstü uyarısında 60 saniye içinde durdurabilir veya bir kez 10 dakika ekleyebilirsin.

### Ön sürümün sınırları

Mac paketi yerel imzalıdır ve Apple noter onayı yoktur. Windows dosyaları imzasızdır ve Microsoft Edge WebView2 Runtime gerektirir. Windows dosyaları çapraz derlendi ve arşiv içerikleri kontrol edildi. Windows cihazında kurulum ve çalışma testi bekliyor. İşletim sistemi bu paketleri engelleyebilir. Kapak kapatma ve elle uyutma komutları geçerliliğini korur.

Ayarlar ve kurallar yerel olarak saklanır. Kullanım analitiği yoktur. İsteğe bağlı günlük sürüm kontrolü GitHub Releases’a bağlanır. Otomatik kurulum yapılmaz. Denetleyicinin sürüm sunabilmesi için herkese açık kararlı bir yayın gerekir. Otomatik sorguyu Genel bölümünden kapatabilirsin.

Sorun bildirirken paket adını, işletim sistemi sürümünü, tekrar adımlarını ve beklenen sonucu ekle. Kişisel dosya yollarını ve hassas çıktıları temizle. Güvenlik sorunlarını özel kanaldan ilet.

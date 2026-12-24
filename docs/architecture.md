# Architecture / Mimari

The desktop and CLI share a Rust engine that starts on demand under the current user. A single engine owns the manual timer and PID watches. The engine starts from the calling executable and exits after a short idle period. Local sockets on macOS and named pipes on Windows carry JSON requests. Settings live in the user's configuration directory under Coffeewake/settings.json. Tests use an isolated COFFEEWAKE_HOME.

Masaüstü ve CLI, kullanıcı hesabında gerektiğinde başlayan Rust motorunu paylaşır. Tek motor manuel zamanlayıcı ve PID takiplerini yönetir. Motor çağıran programdan başlatılır ve kısa bir boşta kalma süresinin ardından kapanır. JSON istekleri macOS'ta yerel soket, Windows'ta adlandırılmış kanal üzerinden iletilir. Tercihler kullanıcı yapılandırma dizinindeki Coffeewake/settings.json dosyasına yazılır. Testler ayrı bir COFFEEWAKE_HOME kullanır.

```mermaid
flowchart TD
    Desktop["Tauri 2 · React · TypeScript"] --> Engine["Rust"]
    CLI["cw / coffeewake"] --> Engine
    Engine --> Config["JSON"]
    Engine --> Mac["IOKit"]
    Engine --> Win["SetThreadExecutionState"]
```

A foreground timer stores its owner's PID and process start time. A background timer has no terminal owner. Watches end on process exit or PID reuse detection. The engine requests display wakefulness only during active sessions. Live sessions do not survive engine crashes or restarts.

Ön plan zamanlayıcısı sahibinin PID ve başlangıç zamanını tutar. Arka plan zamanlayıcısı terminalden bağımsızdır. İşlem sonlandığında veya PID'nin yeniden kullanıldığı algılandığında takip biter. Ekran isteği yalnızca etkin oturumlarda geçerlidir. Motor çöker veya yeniden başlarsa canlı oturumlar geri yüklenmez.

## Planned improvement / Planlanan geliştirme

The open UI currently polls the engine once a second. In a future release, the engine will notify connected clients whenever a session or shared setting changes. This will let the UI reflect CLI commands immediately. Each new CLI query will continue to read the current state directly from the engine.

Açık arayüz şu anda motoru saniyede bir sorguluyor. İleride motor, bir oturum veya ortak ayar değiştiğinde bağlı istemcilere olay gönderecek. Böylece CLI komutlarının etkisi arayüze anında yansıyacak. Her yeni CLI sorgusu güncel durumu doğrudan motordan okumaya devam edecek.

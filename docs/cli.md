# CLI

Both executables accept the same English commands. Run the built binary from its directory or add that directory to your PATH. A second start replaces the current manual timer. PID watches are independent.

İki çalıştırılabilir dosya da İngilizce komutları kabul eder. Dosyayı bulunduğu dizinden çalıştır veya dizini PATH'e ekle. Yeni başlangıç mevcut manuel zamanlayıcının yerini alır. PID takibi bağımsızdır.

## Session limit / Oturum sınırı

If a timer exceeds the shared session limit, `remaining` and `remaining_ms` report the effective time and `timer_limited` is true. Extending the timer does not reset the limit. The display preference applies only while a session is active.

Zamanlayıcı ortak üst sınırı aşarsa `remaining` ve `remaining_ms` geçerli süreyi gösterir, `timer_limited` değeri true olur. Süreyi uzatmak üst sınırı sıfırlamaz. Ekran tercihi yalnızca oturum etkinken uygulanır.

## Desktop installation / Masaüstünden kurulum

In **Settings → CLI**, check each command and select **Install** to copy missing tools for the current user. Use **Update CLI tools** for recognized earlier installations. Modified or unrelated commands are left alone. **Add to PATH** is separate. It appends the folder to the shell profile shown on macOS (zsh or bash) or to the Windows user PATH. Open a new terminal and run `coffeewake version`. The desktop cannot see every shell alias or custom PATH. Use `command -v cw` on macOS or `Get-Command cw` in PowerShell to check which command your shell selects.

**Ayarlar → CLI** bölümünde her komutu kontrol et ve eksik araçları kullanıcı hesabına kopyalamak için **Yükle** düğmesine bas. Tanınan eski kurulumlar için **CLI araçlarını güncelle** düğmesini kullan. Değiştirilmiş veya başka bir programa ait komutlar korunur. **PATH’e ekle** ayrı bir adımdır. macOS’ta gösterilen zsh veya bash profilinin sonuna, Windows’ta kullanıcı PATH’inin sonuna ekler. Yeni terminalde `coffeewake version` çalıştır. Masaüstü uygulaması her takma adı ve özel PATH ayarını göremeyebilir. Terminalin hangi komutu seçtiğini macOS’ta `command -v cw`, PowerShell’de `Get-Command cw` ile kontrol edebilirsin.

## Examples / Örnekler

| Example / Örnek | English | Türkçe |
| --- | --- | --- |
| `cw 1h30m` | Start a background timer | Arka planda zamanlayıcı başlat |
| `cw start 45s --foreground` | Tie this timer to the CLI process. Ctrl+C stops it. | CLI kapanınca veya Ctrl+C ile süreyi bitir |
| `cw start --forever` | Start indefinitely | Süresiz başlat |
| `cw extend 15m` | Extend a timed session | Süreyi uzat |
| `cw status --json` | Show state as JSON | Durumu JSON olarak göster |
| `cw list` | Show timer and tracked PIDs | Zamanlayıcı ve PID listesini göster |
| `cw watch --pid 1234` | Watch a running process | Çalışan işlemi takip et |
| `cw unwatch --pid 1234` | Release a watch without killing the process | İşlemi kapatmadan takibi bırak |
| `cw run -- node build.js` | Track a child process until exit | Başlatılan işlemi çıkana kadar takip et |
| `cw run --foreground -- node build.js` | Release this watch when the CLI exits | CLI kapanınca bu takibi bırak |
| `cw display on` / `off` | Set the display preference | Ekran tercihini değiştir |
| `cw battery-extra` | Add 10 minutes during the 60-second low battery warning | 60 saniyelik düşük pil uyarısında 10 dakika ekle |
| `cw stop` | Stop only the manual timer | Yalnızca manuel zamanlayıcıyı durdur |
| `cw stop --all` | Release all Coffeewake requests | Tüm Coffeewake oturumlarını durdur |
| `cw toggle` | Stop all or start with the configured duration | Tümünü durdur veya ayarlardaki varsayılan süreyle başlat |

Replace 1234 with a live process ID. The child of `cw run` keeps its normal terminal behavior. It is not detached.

1234 yerine çalışan bir işlemin kimliğini gir. `cw run` ile başlatılan işlem normal terminal davranışını korur. Terminalden ayrılmaz.

If the direct child survives terminal closure, the default watch follows it until it exits. With `cw run --foreground -- COMMAND`, the watch also ends when the CLI exits. Coffeewake never kills the child to end a watch. Terminal signals may still terminate the program. Arguments after `--` belong to the child. Power limits and explicit stop commands still apply.

Terminal kapanınca doğrudan başlatılan işlem çalışmaya devam ederse varsayılan takip işlem bitene kadar sürer. `cw run --foreground -- KOMUT` ile CLI kapanınca bu takip de sona erer. Coffeewake takibi bırakmak için işlemi kapatmaz. Terminal sinyalleri programı sonlandırabilir. `--` sonrasındaki seçenekler alt programa iletilir. Güç sınırları ve durdurma komutları geçerlidir.

## Automatic rules / Otomatik takip kuralları

| Command / Komut | English | Türkçe |
| --- | --- | --- |
| `cw auto status` | Show mode, delay and rules | Modu, beklemeyi ve kuralları göster |
| `cw auto list --json` | Show full state including prefs.apps, prefs.paused and rule_pids | Kurallar, duraklatılanlar ve kural PID’leri dahil durumu göster |
| `cw auto on` / `cw auto off` | Enable or disable automatic tracking without deleting rules | Kuralları silmeden otomatik takibi aç veya kapat |
| `cw auto add "Blender"` | Save a persistent rule | Kalıcı kural ekle |
| `cw auto pause "Blender"` | Pause one rule | Bir kuralı duraklat |
| `cw auto resume "Blender"` | Resume that rule | Kuralı yeniden etkinleştir |
| `cw auto remove "Blender"` | Delete the rule | Kuralı sil |
| `cw auto delay 5m` | Wait after the last tracked process ends | Son işlemden sonra 5 dakika bekle |
| `cw auto delay 0` | Remove the delay | Beklemeyi kaldır |

Rules share the desktop’s local settings. You can edit them with the desktop closed. Keep the desktop running for continuous scanning. Use a running app’s name or the full executable path. On macOS you can also use a .app path. When names collide, copy the exact path from the list. Delays range from 0 to 1 hour. Use the same build for the desktop and CLI.

Kurallar masaüstü ayarlarıyla ortaktır. Masaüstü kapalıyken de düzenlenebilir. Sürekli tarama için masaüstü açık kalmalıdır. Çalışan uygulamanın adını veya çalıştırılabilir dosyanın tam yolunu kullan. macOS’ta .app yolu da geçerlidir. Aynı adlı birden fazla uygulama varsa listeden tam yolu kopyala. Bekleme 0 ile 1 saat arasındadır. Masaüstü ve CLI için aynı paketi kullan.

```sh
cw auto add "/Applications/Blender.app"
```

```powershell
cw auto add "C:\Windows\System32\notepad.exe"
```

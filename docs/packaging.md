# Local packaging / Yerel paketleme

## English

Build from the repository root after installing the [desktop prerequisites](../README.md). Use Python 3.9+ and a fresh build directory for each target. These commands create local preview artifacts in `target/packages`. They do not upload files, import certificates, or use a signing service. Stop if Cargo, Tauri and package.json versions differ.

**Apple Silicon** requires an arm64 Mac with the Apple build tools. The script signs the staged copy ad hoc and verifies its disk image. Do not use this script on a Developer ID signed copy intended for notarization.

**Windows x64** requires NSIS 3 with `makensis` on PATH and the Microsoft Rust target. The per-user installer writes to LocalAppData under Programs, adds a Start shortcut and an uninstall entry, and leaves PATH alone. The portable ZIP also includes standalone CLI tools. For an LLVM MinGW cross-build, use the matching target triple for every step and make sure the configured linker and resource tools are available. Always test the result on Windows.

## Türkçe

[Masaüstü ön koşullarını](../README.tr.md) kurduktan sonra depo kökünden başla. Python 3.9+ ve her hedef için temiz bir derleme dizini kullan. Komutlar yerel ön sürüm paketlerini `target/packages` altında üretir. Dosya yüklemez, sertifika eklemez ve imzalama hizmeti kullanmaz. Cargo, Tauri ve package.json sürümleri tutarsızsa devam etme.

**Apple Silicon** için Apple derleme araçları kurulu bir arm64 Mac gerekir. Betik geçici kopyayı yerel olarak imzalar ve disk görüntüsünü doğrular. Apple noter onayına gidecek Developer ID imzalı bir kopyada bu yöntemi kullanma.

**Windows x64** için PATH üzerinde NSIS 3 ile `makensis` ve Microsoft Rust hedefi gerekir. Kurulum geçerli kullanıcının LocalAppData altındaki Programs klasörüne yapılır. Başlat kısayolu ve kaldırma kaydı eklenir. PATH değişmez. Taşınabilir ZIP ayrıca bağımsız CLI araçlarını içerir. LLVM MinGW ile çapraz derleme için her aşamada aynı hedefi kullan. Bağlayıcı ve kaynak araçlarının hazır olduğunu denetle. Sonucu Windows’ta çalıştırarak doğrula.

## Paths inside binaries / İkili dosyalardaki yollar

Rust diagnostics can include local build paths. Before the release build, map the local Cargo folder and checkout to generic paths. If paths contain spaces, use Cargo’s encoded flag list. Keep any existing project flags. The following examples assume the default Cargo home and no other flags.

Rust hata bilgileri yerel derleme yollarını içerebilir. Dağıtım derlemesinden önce Cargo klasörünü ve depo yolunu genel adlarla eşleştir. Boşluk içeren yollar için Cargo’nun kodlanmış seçenek listesini kullan. Mevcut proje seçeneklerini koru. Aşağıdaki örneklerde varsayılan Cargo klasörü ve boş seçenek listesi kabul edilir.

## Commands / Komutlar

### macOS arm64

```sh
export RUSTFLAGS="--remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$PWD=/coffeewake"
cd apps/desktop
pnpm install --frozen-lockfile
pnpm exec tauri build --bundles app --no-sign
node tests/notices.mjs aarch64-apple-darwin
cd ../..
python3 packaging/package.py mac
```

### Windows x64 · PowerShell

```powershell
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$HOME\.cargo=/cargo" + [char]31 + "--remap-path-prefix=$PWD=/coffeewake"
cd apps/desktop
pnpm install --frozen-lockfile
pnpm build
$env:TAURI_ENV_TARGET_TRIPLE = "x86_64-pc-windows-msvc"
node build-cli.mjs
node tests/notices.mjs x86_64-pc-windows-msvc
cd ../..
cargo build --locked --release --target x86_64-pc-windows-msvc -p coffeewake-desktop --features tauri/custom-protocol
python packaging/package.py windows
```

## Release checks / Yayın kontrolleri

- [ ] Match versions, rebuild and check both launcher names. / Sürümleri eşleştir, yeniden derle ve iki komut adını denetle.
- [ ] Review [dependency texts](../licenses/README.md), SDK files and the [draft notes](RELEASE-0.1.0.md). / Bağımlılık metinlerini, SDK dosyalarını ve yayın taslağını incele.
- [ ] Test installation, upgrade and removal on clean accounts. Check shortcuts, power transitions, permissions and CLI persistence. / Temiz hesaplarda kurulum, yükseltme, kaldırma, kısayollar, güç geçişleri, izinler ve CLI kalıcılığını dene.
- [ ] Decide on production signing, notarization and release version before publication. Recompute SHA-256 after signing. / Yayından önce üretim imzalarını, Apple noter onayını ve sürümü kararlaştır. İmzalama sonrasında SHA-256 değerlerini yeniden hesapla.
- [ ] The maintainer publishes manually. Verify project links and update checks after publication. / Proje sahibi elle yayımlar. Yayından sonra bağlantıları ve sürüm kontrollerini doğrula.

<p align="center">
  <img src="assets/coffeewake.svg" width="88" alt="">
</p>

<h1 align="center">Coffeewake</h1>

<p align="center">Dosya indirirken, kod derlerken veya video dışa aktarırken bilgisayarını uyanık tut.</p>

<p align="center">
  <a href="docs/RELEASE-0.1.0.md"><img src="assets/badges/preview-tr.svg" alt="Ön sürüm · 0.1.0"></a>
  <a href="docs/packaging.md"><img src="assets/badges/macos.svg" alt="macOS · Apple Silicon"></a>
  <a href="docs/packaging.md"><img src="assets/badges/windows-tr.svg" alt="Windows · x64 derleme"></a>
  <a href="LICENSE"><img src="assets/badges/license-tr.svg" alt="Lisans · MIT"></a>
</p>

<p align="center">
  <a href="https://github.com/0berkekaya/coffeewake/actions/workflows/macos.yml"><img src="https://github.com/0berkekaya/coffeewake/actions/workflows/macos.yml/badge.svg?branch=main&amp;event=push" alt="macOS CI"></a>
  <a href="https://github.com/0berkekaya/coffeewake/actions/workflows/windows.yml"><img src="https://github.com/0berkekaya/coffeewake/actions/workflows/windows.yml/badge.svg?branch=main&amp;event=push" alt="Windows CI"></a>
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.tr.md">Türkçe</a> · <a href="docs/cli.md">CLI rehberi</a> · <a href="CONTRIBUTING.md">Katkıda bulun</a>
</p>

## Zamanlayıcı başlat

Hazır sürelerden birini seç veya süreyi dakika olarak gir. Sunum yaparken **Ekranı açık tut** seçeneğini aç. Kapalı bırakırsan bilgisayar çalışmaya devam ederken ekran uykuya geçebilir.

<p align="center">
  <img src="assets/screenshots/panel-tr-light.png" width="45%" alt="Açık temada zamanlayıcı çalışıyor, ekran uykuya geçebilir">
  &nbsp;
  <img src="assets/screenshots/panel-tr-dark.png" width="45%" alt="Koyu temada zamanlayıcı çalışıyor, ekran açık tutuluyor">
</p>

## Uygulama çalışırken uyanık tut

**Ayarlar → Otomatik Mod** bölümünde çalışan bir uygulamayı tek seferliğine izle veya her açılışta takip etmek için kaydet. Aşağıdaki örnekte HandBrake çalışıyor. Coffeewake, Blender’ı bir sonraki açılışında otomatik olarak takip edecek.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/auto-tr-dark.png">
  <img src="assets/screenshots/auto-tr-light.png" width="100%" alt="Otomatik Mod ekranında çalışan HandBrake ve kalıcı takibe eklenmiş Blender">
</picture>

## Sorun giderme

**Ayarlar → Tanılama → Motoru test et** ile sayaç başlatmadan bağlantıyı kontrol et. Yavaşlık için 30, 60 veya 120 saniyelik kayıt başlat, sorunu tekrarla ve Tanılama’ya dön. CPU ve bellek ölçümleri masaüstü ile motor işlemlerini kapsar. Ayrı çalışan web görünümü işlemleri hariçtir. Kayıt yeni bir kayda veya uygulamadan çıkışa kadar bellekte kalır.

Yerel günlük yalnızca zaman damgalarıyla hata ve uyarı kodlarını tutar. Sınır 7 gün ve 5 MB. Günlüğü silebilir veya İndirilenler’e metin dosyası olarak aktarabilirsin. **Hata bildir** ile raporu ve son beş olayı incele. Taslağı açtığında önizleme ve isteğe bağlı açıklaman GitHub’a iletilir. Göndermeden önce kişisel bilgileri çıkar. [Güvenlik sorunlarını özel bildir](SECURITY.md).

## Başlarken

**0.1.0 ön sürümü** Apple Silicon işlemcili Mac’te denendi. Windows x64 için masaüstü uygulaması ve CLI çapraz derlendi. İki platformda da otomatik testler çalışıyor. Windows kurulumunu ve arayüzünü gerçek cihazlarda test ediyoruz.

[Ön sürüm notları](docs/RELEASE-0.1.0.md) · [CLI rehberi](docs/cli.md) · [Paketleme](docs/packaging.md) · [Üçüncü taraf bildirimleri](licenses/README.md)

### Yerel paketi kullanma

- **Mac arm64** — DMG içindeki uygulamayı Uygulamalar’a taşı. ZIP ayrıca bağımsız komutları içerir. Paket yerel imzalıdır ve Apple noter onayı yoktur.
- **Windows x64** — Kurulum programını kullan veya taşınabilir ZIP’i tüm dosyalarıyla çıkar. Microsoft Edge WebView2 Runtime gerekir. Windows dosyaları imzasızdır.
- **İlk kullanım** — Menü çubuğu veya tepsi simgesine tıkla. Ayarlar → CLI içinden araçları yükle. PATH değişirse yeni bir terminal aç. Kalıcı kural taraması için masaüstünü açık bırak.

Masaüstü uygulaması ve CLI aynı motoru kullanır. Terminalden başlattığın sayacı panelden takip edebilir, panelden başlattığın oturumu `cw status` ile kontrol edebilirsin.

```sh
cw 15m
cw status
cw stop
cw auto list
```

### Kaynaktan derleme

Güncel kararlı Rust araç zinciri ve platform derleme araçları kuruluysa depo kökünde aşağıdaki komutları çalıştırabilirsin.

```sh
cargo test
cargo run -p coffeewake --bin cw -- 10m
cargo run -p coffeewake --bin cw -- status --json
cargo run -p coffeewake --bin cw -- stop
```

`cw` ve `coffeewake` dosyaları `target/debug` dizininde oluşur. [CLI örnekleri](docs/cli.md)

Masaüstü için Node.js 22.12+ veya 24+, pnpm 11, Rust ve [Tauri ön koşulları](https://v2.tauri.app/start/prerequisites/) gerekir. İki bileşen için aynı Rust sürümünü kullan.

```sh
cd apps/desktop
pnpm install --frozen-lockfile
pnpm exec tauri build --debug --no-bundle
```

Tauri derlemesi iki CLI dosyasını uygulamaya gömer. [Ayarlar → CLI](docs/cli.md) üzerinden yükleyebilirsin. Yalnızca Cargo ile masaüstünü derlerken önce masaüstü dizininde `node build-cli.mjs` çalıştır.

Depo kökünden `target/debug/coffeewake-desktop` dosyasını çalıştır. Windows'ta `.exe` ekle. Mac'te yerel uygulama paketi için masaüstü dizininde `pnpm exec tauri build --debug --bundles app --no-sign` komutunu kullanabilirsin. Bu paket yalnızca yerel test içindir.

## Özellikler ve ayarlar

Özel süre kısa bir duraklamanın ardından veya Enter ile başlar. Paneli onaydan önce gizlersen bekleyen süre girişi iptal edilir. Başlamış bir oturum panel gizlendiğinde devam eder. Uygulamadan çıkmak için simgenin sağ tık menüsünü kullan.

Pil koruması varsayılan olarak %20 eşiğiyle açıktır. Eşik %5–90 arasında ayarlanır. Pil gücündeyken masaüstü panelinde 60 saniye içinde durdurabilir veya 10 dakika ekleyebilirsin. Yanıt gelmezse motor PID takipleri dahil kendi uyku engellerini kaldırır. Bu özellik pil verisine erişim gerektirir. Tek başına CLI açılır uyarı göstermez.

macOS’ta çekirdek simgesine tıklayınca panel ilgili ekrana taşınır. Uygun SDK ile macOS 26 ve üzerinde NSGlassEffectView, önceki sürümlerde NSVisualEffectView kullanılır. Hareketi Azalt açıldığında animasyonlar devre dışı kalır. Windows 11’de Ayarlar penceresi öncelikle Mica, tepsi paneli destekleniyorsa Acrylic kullanır.

**Ayarlar → Genel → Saydamlık** bölümünde başlangıç değeri manuel %50’dir. **Sistemi takip et** açılınca manuel saydamlık satırı gizlenir. Sistem efektleri açıkken %50 saydamlık, kapalıyken opak arka plan kullanılır. Takibi kapattığında son manuel değerin geri gelir. Cihaz cam efektini desteklemiyorsa arka plan opak kalır.

**Kısayollar** bölümünde ⌥ ⇧ A ile Coffeewake açılıp kapanır, ⌥ ⇧ S ile panel açılır. Windows’ta ⌥ yerine Alt kullanılır. Ekran kontrolüne ve ilk hazır süreyi başlatmaya da kısayol atanabilir.

**Otomatik Mod** bölümünde çalışan bir uygulamayı bir kez izle veya kalıcı listeye ekle. Kural tam dosya yoluna bağlıdır. Uygulamayı taşırsan yeniden ekle. Coffeewake çalışırken kurallar yaklaşık saniyede bir kontrol edilir. Tümünü durdur, açık işlemleri yeniden başlatılana kadar dışarıda bırakır.

**Sağ tık menüsünde** durum, etkin işlem sayısı, kalıcı uygulama takibi, hazır süreler ve özel süre bulunur. Ekran anahtarı ve kısayolu yalnızca etkin oturumlarda çalışır. Güç ve Pil sayfasında sonraki oturumlar için ekran tercihini kaydedebilirsin. Aktif işlemler alt menüsünde takibi bırakmak işlemi sonlandırmaz.

**Bildirimler** sayfasından tek bir olayı veya tüm sistem bildirimlerini kapatabilirsin. Zamanlayıcı ve takip tamamlandığında, ayrıca düşük pil nedeniyle durulduğunda bildirimler varsayılan olarak açıktır. Sistem izinleri ve Odak modu gösterimi etkileyebilir. Düşük pilde ek süre paneli ayrı çalışır.

**Güç** bölümünde yalnızca prize bağlıyken çalışmayı veya fiş çekilince durmayı seçebilirsin. Varsayılan olarak süre sınırı yoktur. Sınır koyarsan manuel oturumlar, CLI ve takipler aynı süreyi paylaşır. Yeni takip sayacı sıfırlamaz. Süre dolduğunda takip edilen uygulamalar çalışmaya devam eder.

**Genel** bölümünden oturum açıldığında başlatmayı etkinleştirmeden önce uygulamayı kalıcı konumuna taşı. Simgeyi gizlediysen Coffeewake’i tekrar açarak panele dönebilirsin.

**Hakkında** bölümünden elle sürüm kontrolü yapabilirsin. Varsayılan olarak açık olan günlük kontrol, 0berkekaya/coffeewake deposunun son kararlı sürümünü GitHub API üzerinden sorgular. Otomatik kontrolü kapatabilirsin. Güncellemeler kendiliğinden kurulmaz.

Pil tükenebilir. Kullanıcının uyutma komutu, kapak kapatma ve işletim sistemi güç ilkeleri geçerlidir. Telemetri ve kullanım analitiği yok.

[Mimari](docs/architecture.md) · [Katkı](CONTRIBUTING.md) · [Güvenlik](SECURITY.md) · [MIT](LICENSE)

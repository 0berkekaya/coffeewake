<img src="assets/coffeewake.svg" alt="Coffeewake" width="80">

# Coffeewake

[English](README.md) · [Türkçe](README.tr.md)

Coffeewake, zamanlayıcı veya takip edilen bir işlem çalışırken bilgisayarın boşta kalıp uyumasını engeller. Ekran bağımsız olarak kapanabilir.

**0.1.0 yerel test sürümü.** Apple Silicon Mac üzerinde denendi. Windows x64 için masaüstü ve CLI çapraz derlendi. Windows üzerinde çalıştırma testi bekliyor.

[Ön sürüm notları](docs/RELEASE-0.1.0.md) · [CLI rehberi](docs/cli.md) · [Paketleme](docs/packaging.md) · [Üçüncü taraf bildirimleri](licenses/README.md)

## Yerel paketi kullanma

- **Mac arm64** — DMG içindeki uygulamayı Uygulamalar’a taşı. ZIP ayrıca bağımsız komutları içerir. Paket yerel imzalıdır ve Apple noter onayı yoktur.
- **Windows x64** — Kurulum programını kullan veya taşınabilir ZIP’i tüm dosyalarıyla çıkar. Microsoft Edge WebView2 Runtime gerekir. Windows dosyaları imzasızdır.
- **İlk kullanım** — Menü çubuğu veya tepsi simgesine tıkla. Ayarlar → CLI içinden araçları yükle. PATH değişirse yeni bir terminal aç. Kalıcı kural taraması için masaüstünü açık bırak.

```sh
cw 15m
cw status
cw stop
cw auto list
```

## İlk deneme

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

## Kapsam

İlk sürümde tepsi paneli, değiştirilebilir süreler, özel dakika girişi, ekran kontrolü, açık ve koyu tema, Türkçe ve İngilizce arayüz, PID takibi ve bağımsız CLI var. Özel süre kısa bir duraklamanın ardından veya Enter ile başlar. Paneli onaydan önce gizlersen bekleyen süre girişi iptal edilir. Başlamış bir oturum panel gizlendiğinde devam eder. Uygulamadan çıkmak için simgenin sağ tık menüsünü kullan.

Pil koruması varsayılan olarak %20 eşiğiyle açıktır. Eşik %5–90 arasında ayarlanır. Pil gücündeyken masaüstü panelinde 60 saniye içinde durdurabilir veya 10 dakika ekleyebilirsin. Yanıt gelmezse motor PID takipleri dahil kendi uyku engellerini kaldırır. Bu özellik pil verisine erişim gerektirir. Tek başına CLI açılır uyarı göstermez.

macOS’ta çekirdek simgesine tıklayınca panel ilgili ekrana taşınır. Uygun SDK ile macOS 26 ve üzerinde NSGlassEffectView, önceki sürümlerde NSVisualEffectView kullanılır. Hareketi Azalt açıldığında animasyonlar devre dışı kalır. Desteklenen Windows sürümlerinde Acrylic kullanılır.

**Ayarlar → Genel → Saydamlık** bölümünde başlangıç değeri manuel %50’dir. **Sistemi takip et** açılınca manuel saydamlık satırı gizlenir. Sistem efektleri açıkken %50 saydamlık, kapalıyken opak arka plan kullanılır. Takibi kapattığında son manuel değerin geri gelir. Cihaz cam efektini desteklemiyorsa arka plan opak kalır.

**Kısayollar** bölümünde ⌥ ⇧ A ile Coffeewake açılıp kapanır, ⌥ ⇧ S ile panel açılır. Windows’ta ⌥ yerine Alt kullanılır. Ekran kontrolüne ve ilk hazır süreyi başlatmaya da kısayol atanabilir.

**Otomatik Mod** bölümünde çalışan bir uygulamayı bir kez izle veya kalıcı listeye ekle. Kural tam dosya yoluna bağlıdır. Uygulamayı taşırsan yeniden ekle. Coffeewake çalışırken kurallar yaklaşık saniyede bir kontrol edilir. Tümünü durdur, açık işlemleri yeniden başlatılana kadar dışarıda bırakır.

**Sağ tık menüsünde** durum, etkin işlem sayısı, kalıcı uygulama takibi, hazır süreler ve özel süre bulunur. Ekran anahtarı ve kısayolu yalnızca etkin oturumlarda çalışır. Güç ve Pil sayfasında sonraki oturumlar için ekran tercihini kaydedebilirsin. Aktif işlemler alt menüsünde takibi bırakmak işlemi sonlandırmaz.

**Bildirimler** sayfasından tek bir olayı veya tüm sistem bildirimlerini kapatabilirsin. Zamanlayıcı ve takip tamamlandığında, ayrıca düşük pil nedeniyle durulduğunda bildirimler varsayılan olarak açıktır. Sistem izinleri ve Odak modu gösterimi etkileyebilir. Düşük pilde ek süre paneli ayrı çalışır.

**Güç** bölümünde yalnızca prize bağlıyken çalışmayı veya fiş çekilince durmayı seçebilirsin. Varsayılan olarak süre sınırı yoktur. Sınır koyarsan manuel oturumlar, CLI ve takipler aynı süreyi paylaşır. Yeni takip sayacı sıfırlamaz. Süre dolduğunda takip edilen uygulamalar çalışmaya devam eder.

**Genel** bölümünden oturum açıldığında başlatmayı etkinleştirmeden önce uygulamayı kalıcı konumuna taşı. Simgeyi gizlediysen Coffeewake’i tekrar açarak panele dönebilirsin.

**Hakkında** bölümünden elle sürüm kontrolü yapabilirsin. Varsayılan olarak açık olan günlük kontrol, 0berkekaya/coffeewake deposunun son kararlı sürümünü GitHub API üzerinden sorgular. Otomatik kontrolü kapatabilirsin. Güncellemeler kendiliğinden kurulmaz. Bağlantılar ve sürüm bilgileri depo ve ilk sürüm yayımlandığında kullanılabilir.

Pil tükenebilir. Kullanıcının uyutma komutu, kapak kapatma ve işletim sistemi güç ilkeleri geçerlidir. Telemetri ve kullanım analitiği yok.

[Mimari](docs/architecture.md) · [Katkı](CONTRIBUTING.md) · [Güvenlik](SECURITY.md) · [MIT](LICENSE)

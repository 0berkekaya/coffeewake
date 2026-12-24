# Contributing / Katkıda bulunma

## English

Open an issue before larger changes. Describe the operating system, intended workflow and effect on battery life. Use fictional data in examples. See [README](README.md) for build instructions.

1. Fork [Coffeewake](https://github.com/0berkekaya/coffeewake/fork) and create a branch from the latest `main`.
2. Push changes to your fork and open a pull request against `0berkekaya/coffeewake:main`. You don't need write access to this repository.
3. Wait for the maintainer to approve the CI run for your fork. This lets GitHub test your code and does not approve the merge.
4. Resolve review conversations and keep the branch up to date. Both macOS and Windows checks must pass before the maintainer can merge.

After the desktop build, run the checks below. Include tested and untested platforms and light and dark screenshots for UI changes. Update documentation in both languages. Keep the CLI independent of the desktop. The maintainer decides which changes to merge.

## Türkçe

Büyük değişikliklerden önce bir konu aç. İşletim sistemini, kullanım amacını ve pil üzerindeki etkiyi anlat. Örneklerde kurgu veri kullan. Derleme adımları için [Türkçe README](README.tr.md) dosyasına bak.

1. [Coffeewake’i fork’la](https://github.com/0berkekaya/coffeewake/fork) ve güncel `main` dalından yeni bir dal oluştur.
2. Değişiklikleri kendi kopyana gönder ve `0berkekaya/coffeewake:main` dalına bir pull request aç. Bu depoda yazma yetkisine ihtiyacın yok.
3. Proje sahibinin CI çalıştırmasına izin vermesini bekle. Bu izin yalnızca testleri başlatır. Birleştirme kararını proje sahibi ayrıca verir.
4. İnceleme yorumlarını yanıtla, açık konuları çöz ve dalını güncel tut. Birleştirme için macOS ve Windows kontrollerinin ikisi de geçmeli.

Masaüstünü derledikten sonra aşağıdaki kontrolleri çalıştır. Denediğin ve deneyemediğin platformları belirt. Arayüz değişiklikleri için açık ve koyu tema görüntülerini ekle. Belgeleri iki dilde güncelle. CLI'nin masaüstünden bağımsız kalmasını sağla. Son birleştirme kararı proje sahibine aittir.

## Checks / Kontroller

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --locked --all-targets -- -D warnings
cd apps/desktop
pnpm build
node --experimental-strip-types tests/localization.mjs
node --experimental-strip-types tests/transparency.mjs
```

For dependency changes, rebuild the target and run the [notice checks](docs/packaging.md). Use a temporary COFFEEWAKE_HOME for manual testing. Never commit personal settings or signatures.

Bağımlılık değişikliklerinde hedefi yeniden derle ve [bildirim kontrollerini](docs/packaging.md) çalıştır. Elle test için geçici COFFEEWAKE_HOME kullan. Kişisel ayarları ve imza bilgilerini depoya ekleme.

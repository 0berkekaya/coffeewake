# Contributing / Katkıda bulunma

## English

Open an issue before larger changes. Describe the operating system, intended workflow and effect on battery life. Use fictional data in examples. See [README](README.md) for build instructions.

Work on a focused branch and send a pull request for maintainer review. After the desktop build, run the checks below. Include tested and untested platforms and light and dark screenshots for UI changes. Update documentation in both languages. Keep the CLI independent of the desktop. The maintainer decides which changes to merge.

## Türkçe

Büyük değişikliklerden önce bir konu aç. İşletim sistemini, kullanım amacını ve pil üzerindeki etkiyi anlat. Örneklerde kurgu veri kullan. Derleme adımları için [Türkçe README](README.tr.md) dosyasına bak.

Her değişiklik için ayrı dal açıp inceleme isteği gönder. Masaüstünü derledikten sonra aşağıdaki kontrolleri çalıştır. Denediğin ve deneyemediğin platformları belirt. Arayüz değişiklikleri için açık ve koyu tema görüntülerini ekle. Belgeleri iki dilde güncelle. CLI'nin masaüstünden bağımsız kalmasını sağla. Son birleştirme kararı proje sahibine aittir.

## Checks / Kontroller

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --locked --all-targets -- -D warnings
cd apps/desktop
pnpm build
node --experimental-strip-types tests/localization.mjs
```

For dependency changes, rebuild the target and run the [notice checks](docs/packaging.md). Use a temporary COFFEEWAKE_HOME for manual testing. Never commit personal settings or signatures.

Bağımlılık değişikliklerinde hedefi yeniden derle ve [bildirim kontrollerini](docs/packaging.md) çalıştır. Elle test için geçici COFFEEWAKE_HOME kullan. Kişisel ayarları ve imza bilgilerini depoya ekleme.

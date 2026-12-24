# Third-party notices / Üçüncü taraf bildirimleri

## English

The desktop build uses the locked Rust dependency graph for its target and the installed JavaScript dependency tree. It collects package declarations and license files from package roots. Each entry in `fallback.json` matches an exact package version and license expression. These local copies fill gaps in the published crates. A missing text stops generation. The inventory may include build tools. It is not a legal opinion.

- Each fallback entry links to the upstream Git revision recorded by Cargo. The generated report links to crate archives and npm packages. It groups identical texts and lists the corresponding numbers beside each package.
- The objc2 family includes the upstream licensing explanation and the permission text of the [MIT license](https://spdx.org/licenses/MIT.html). The upstream document links to license identifiers. No missing author or year was inferred.
- `dwrote` and `selectors` use the [Mozilla Public License 2.0](https://www.mozilla.org/en-US/MPL/2.0/). The source URLs in the report point to the original, unmodified crate archives.
- Both Pathfinder packages declare MIT or Apache 2.0. The files use the [Pathfinder repository texts](https://github.com/servo/pathfinder/tree/c1baff34ca00e0fa77d9f5ca015dbbdc0b5268c0) from the SIMD revision in the manifest plus the project copyright from the source headers.
- The Windows x64 loader matches the DLL in [WebView2 1.0.3800.47](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47) by SHA-256. Both SDK files ship in the notices. The installer also includes NSIS 3.13’s COPYING file.

Review new dependency versions and all shipped binaries before release. Rebuild both targets, run the notices tests, and check the final packages. Preserve the original license texts.

## Türkçe

Masaüstü derlemesi hedef platformun kilitlenmiş Rust bağımlılıklarını ve kurulu JavaScript paketlerini tarar. Paket beyanları ile kök dizindeki lisans dosyalarını toplar. `fallback.json` girdileri tam sürüm ve lisans ifadesiyle eşleşir. Yerel metinler yayımlanan paketlerdeki eksikleri tamamlar. Metin bulunamazsa üretim durur. Listede derleme araçları da bulunabilir. Bu kontrol hukuki görüş niteliği taşımaz.

- Her ek kayıt Cargo’nun belirttiği kaynak revizyonuna bağlanır. Rapor, crate arşivlerine ve npm paketlerine bağlantı içerir. Aynı metinler tek yerde toplanır ve ilgili paketlerin yanında numaraları gösterilir.
- objc2 ailesi için kaynak projenin açıklaması ve MIT izin metni bulunur. Eksik yazar ve yıl bilgileri tahmin edilmedi.
- `dwrote` ile `selectors` için Mozilla Public License 2.0 metni bulunur. Rapordaki bağlantılar özgün, değiştirilmemiş kaynak arşivlerine gider.
- İki Pathfinder paketi için SIMD revizyonundaki MIT ve Apache 2.0 metinleri ile kaynak dosyalarındaki proje telif bildirimi kullanıldı.
- Windows x64 yükleyici DLL’si, WebView2 1.0.3800.47 paketindeki dosyayla SHA-256 üzerinden doğrulanır. İki SDK metni bildirimlere eklenir. Kurulum programı NSIS 3.13 COPYING dosyasını da içerir.

Yayından önce değişen sürümleri ve dağıtılan dosyaları denetle. İki hedefi yeniden derle, bildirim testlerini çalıştır ve son paketleri kontrol et. Özgün lisans metinlerini koru.

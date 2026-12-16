# GMetrics Desk — Rust geçişi

Python uygulaması korunur. Main dalına birleştirme yalnızca kullanıcı Windows'ta denedikten ve açıkça onayladıktan sonra yapılır.

## Windows geliştirme

Rust stable ve Visual Studio C++ Build Tools kurulu PowerShell:

    cd rust
    cargo test
    cargo run
    cargo build --release

Çıktı: target/release/gmetrics-desk.exe

## Durum

1. 33 rapor tanımı, tarih hesapları, Türkçe biçimlendirme, dönem karşılaştırma, site eşleştirme, CSV/Markdown tablo çıktısı ve egui önizleme.
2. OAuth masaüstü PKCE/state/loopback, mevcut Python refresh tokenını yalnızca okuma, bellek içi oturum ve yenileme, üç Google API için doğrudan REST, kaynak listeleme, 33 raporun yürütme motoru, temiz/şüpheli ve birleşik rapor için istek kapsamlı önbellek. API hataları ayrı raporlara yansır. Kısmi kaynak listesi diğer hizmetleri engellemez.

Henüz Google bağlantısı arayüze bağlanmadı; gerçek hesapla test yapılmadı. Yeni OAuth anahtarları şu aşamada diske yazılmaz; eski Python tokenı varsa aynı OAuth istemcisi ve gerekli izinlerle yeniden kullanılabilir. Mevcut Python dosyaları değiştirilmez. Kimlik bilgilerini Git'e eklemeyin.

## Kalan işler

- Arka plan işçisi ile UI bağlantısı, kaynak seçiciler, otomatik eşleştirme ve canlı tablo gösterimi.
- Ayar ve dışa aktarma uyumluluğu; Windows'ta gerçek hesapla kabul testi.
- Güvenli kalıcı oturum seçeneği, Cargo.lock, paket ve CI doğrulaması.
- Hata senaryoları ve çevrimdışı HTTP entegrasyon testleri.

Kaynaklar: https://developers.google.com/identity/protocols/oauth2/native-app ; https://developers.google.com/adsense/management/reference/rest/v2/accounts.reports/generate ; https://developers.google.com/analytics/devguides/config/admin/v1/rest/v1beta/accountSummaries/list

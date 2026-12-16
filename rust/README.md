# GMetrics Desk — Rust geçişi

Python uygulaması korunur. Main dalına birleştirme yalnızca kullanıcı Windows'ta denedikten ve açıkça onayladıktan sonra yapılır.

## Windows geliştirme

Rust stable ve Visual Studio C++ Build Tools kurulu PowerShell:

    cd rust
    cargo test
    cargo run
    cargo build --release

Çıktı: target/release/gmetrics-desk.exe

## Kullanım (geliştirme sürümü)

Mevcut Python uygulamasındaki client_secret.json dosyasının bulunduğu klasörü arayüzde seçin (varsayılan olarak otomatik aranır). Google'a bağlanın; aynı klasörde uygun Python token.json varsa yalnızca okunur ve yenilenir, yoksa tarayıcıda izin istenir. Yeni token bellekte tutulur, diske yazılmaz. Hesapları ve tarih aralığını seçip Getir'e basın. Soldan raporu seçin, başlıkla sıralayın; CSV veya tümünü Markdown kaydedin. Çıktı klasörü düzenlenebilir. Mevcut ayarlar ilk kullanımda okunur, Rust ayarları ayrı ayarlar-rust.json dosyasına yazılır.

## Durum

1. 33 rapor tanımı, tarih hesapları, Türkçe biçimlendirme, dönem karşılaştırma, site eşleştirme, CSV/Markdown tablo çıktısı.
2. OAuth masaüstü PKCE/state/loopback, Python refresh tokenını yalnızca okuma, bellek içi oturum, üç Google API REST istemcisi, kaynak listeleme, rapor motoru, birleşik rapor için önbellek.
3. Arka plan işçisi, canlı hesap ve site seçimleri, otomatik eşleştirme, tarih ve trafik filtreleri, tablo görüntüleme/sıralama, açık/koyu tema, ayrı ayar dosyası, çakışmayan CSV/Markdown çıktıları ve hata/ilerleme göstergesi.

## Kalan işler

- CI derleme ve test sonuçlarının doğrulanması; gerçek Google hesabıyla Windows kabul testi.
- Güvenli kalıcı oturum seçeneği, Cargo.lock, paket doğrulaması.
- Ayar/rapor karşılaştırma testleri, hata senaryoları ve çevrimdışı HTTP entegrasyon testleri.
- Arayüzün fiziksel Windows ortamında kullanılabilirlik kontrolü.

Kimlik bilgilerini, ayarları ve rapor çıktılarını Git'e eklemeyin. Python kaynakları ve ayarları değiştirilmez. Bu aşama işlevsel önizleme adayıdır, doğrulanmış sürüm değildir.

Kaynaklar: https://developers.google.com/identity/protocols/oauth2/native-app ; https://developers.google.com/adsense/management/reference/rest/v2/accounts.reports/generate ; https://developers.google.com/analytics/devguides/config/admin/v1/rest/v1beta/accountSummaries/list

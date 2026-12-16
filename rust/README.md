# GMetrics Desk — Rust geçişi

Bu dal Python uygulamasını koruyarak Rust sürümünü ayrı bir klasörde geliştirir. Main dalına birleştirme yalnızca kullanıcı Windows'ta denedikten ve açıkça onayladıktan sonra yapılacaktır.

## Derleme (Windows)

Rust stable ve Visual Studio C++ Build Tools kurulu bir PowerShell'de:

    cd rust
    cargo test
    cargo run
    cargo build --release

Çıktı: target/release/gmetrics-desk.exe

## Durum

İlk aşamada 33 raporun envanteri, tarih hesaplama, Türkçe biçimlendirme, karşılaştırma tabloları, site eşleştirme, CSV/Markdown tablo çıktısı, GA4/SC/AdSense saf REST dönüşümleri ve egui önizleme kabuğu eklendi. Bu sürüm Google'a bağlanmaz ve gerçek veri göstermez. Derleme/test sonucu alınmadan tamamlanmış kabul edilmez.

Sonraki işler: OAuth masaüstü akışı (PKCE, state, loopback, refresh), ağ istemcisi, kaynak listeleme, canlı rapor yürütme, özel temiz/şüpheli raporlar, önbellek, ayar uyumluluğu, tam dışa aktarma, arayüz ve Windows kabul testi.

Mevcut client_secret.json ve token.json dosyalarını depoya eklemeyin. Rust sürümünün credential geçişi ayrıca doğrulanacaktır.

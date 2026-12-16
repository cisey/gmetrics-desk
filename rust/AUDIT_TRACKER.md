# Dot bağımsız denetimi — bulgu takip defteri
Tarih: 2026-12-16. Denetlenen Rust: 8e4d9fb74df3b29778ad49ac7a301587772d39c2. Python: 39d577cefed31a5c91773e1a9761bf7d2d060ef5.
Kaynak: Kullanıcının yüklediği GMETRICS_DESK_RUST_BAGIMSIZ_DENETIM.md.txt. Bu tablo raporun yerine geçmez.
Denetim kararı: önizleme; üretime ve main ile birleştirmeye hazır değil.
Kanıt: Dot Linux ve Windows CI 34 Rust, 12 Python testi; fmt ve clippy başarısız. Mutasyon mevcut testlerden geçti; ayrı fixture yakaladı. Fiziksel Windows/gerçek hesap denenmedi.
Durumlar: açık, uygulama kısmi, test bekliyor, doğrulandı. Doğrulandı yalnızca aynı commit kanıtıyla.

| ID | Önem | Bulgu | Durum | Kabul / kalan |
|---|---|---|---|---|
| GMD-01 | Yüksek | Ölçülmemiş gelir/sayım sıfır | Test bekliyor | Gerçek sıfır -100%, eksik boş, günlük ayrım ve normal özet; kısmi kalite metadata GMD-04 ile |
| GMD-02 | Yüksek | Yanlış otomatik eşleme ve birleşik kapsam | Açık | Tam kimlik, öneri ve açık onay; yanlış/tüm hesapta RPM yok |
| GMD-03 | Yüksek | Para birimi/saat dilimi | Açık | GA/AD metadata, görünür birim, farklı dilimde RPM yok |
| GMD-04 | Yüksek | Şema ve kısmi veri | Uygulama kısmi | Üretim başlık ve tarih alanı kontrolü eklendi; metadata, boş neden, tipler, kalite ve kaynak listesi hâlâ açık |
| GMD-05 | Orta | Tarih/SC kesinleşme | Açık | PT ve gerçek kapsam; taze veri/boş tarih |
| GMD-06 | Orta | Kota/sayfalama/başarısız tekrar | Uygulama kısmi | GA değişen toplam kontrolü; retry, limit, cache ve taşıyıcı testleri açık |
| GMD-07 | Yüksek | İptal gecikmesi/son rapor | Uygulama kısmi | Son rapor kontrolü ve test eklendi; ağ ve OAuth iptal, gecikme ölçümü açık |
| GMD-08 | Orta | Oturum kaynağı/hesap değişimi | Açık | Ayrı giriş, kasa silme/Google izni, kısmi kapsam |
| GMD-09 | Orta | CSV/Markdown enjeksiyon | Açık | Geniş karakterler, güvenli Markdown, Excel |
| GMD-10 | Orta | Görünen sıra dışa aktarımda yok | Açık | Sıra, 200 sınırı, Türkçe karşılaştırma |
| GMD-11 | Orta | Tema/yol/DPI | Açık | Kalıcı tercihler, Windows GUI, ölçüm |
| GMD-12 | Yüksek | Zayıf fixture/mutasyon | Uygulama kısmi | 111/112/211/212 regresyonu eklendi; mutasyonun CI'da kırılması, gerçek parser→tablo→çıktı zincirleri açık |
| GMD-13 | Orta | Temiz Windows/runtime/tekrar üretim | Açık | Runtime belgesi, sabit zincir, fiziksel Windows |
| GMD-14 | Orta | Format/Clippy/PR kapısı | Açık | Uyarı bastırmadan düzeltme, PR CI |
| GMD-15 | Orta | Atomik çıktı ve kimlik hijyeni | Açık | Geçici dosya, paket izin listesi, disk hata testleri |
| GMD-16 | Düşük | Kanal filtresi etiketi | Açık | Gerçek kanal listesi ve profil |
| GMD-17 | Düşük | Bağımlılık bakım uyarıları | Açık | chrono/paste/ttf-parser ters bağımlılık ve bakım planı |

## Değişiklik 1
Eksik veri ve şema, GA toplam değişimi, son rapor iptal ve ayırt edici günlük metrik fixture. Önceki testin eksik sayımda 0 bekleyen assertion'ı bilinçli olarak daha sıkı hale getirildi; hiçbir test silinmedi. Aynı işlev gerçek 0 için ayrı testle korunur. Test sonuçları bekliyor. Fiziksel Windows ve gerçek Google hesabı kabulü olmadan kapatma yok.

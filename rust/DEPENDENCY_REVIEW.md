# GMD-17 bağımlılık bakım kaydı
Denetim temeli: 8e4d9fb. Dot'un OSV taramasında üç bakım uyarısı; doğrulanmış istismar iddiası yok. Kilit dosyası değişmedi.

| Paket | RustSec | Cargo.lock doğrudan üst paketleri (tüm hedefler) | Plan |
|---|---|---|---|
| chrono 0.4.46 | RUSTSEC-2026-0543 | gmetrics-desk | Tarih/saat kullanım envanteri, sürdürülen alternatif (ör. time veya jiff) değerlendirmesi; tarih aralığı, yerel tarih, artık yıl, Retry-After ve Türkçe çıktı testleri korunmalı. |
| paste 1.0.15 | RUSTSEC-2024-0436 | metal | Üst bağımlılığı güncelleme/alternatif; doğrudan kaldırmaya çalışmadan Windows ters bağımlılık ağacı doğrulanmalı. |
| ttf-parser 0.25.1 | RUSTSEC-2026-0192 | owned_ttf_parser | Grafik/font zincirinde sürdürülen sürüm/alternatif; Türkçe glif, DPI, Windows açılış kabulü. |

RustSec kaynakları: https://rustsec.org/advisories/RUSTSEC-2026-0543.html ; https://rustsec.org/advisories/RUSTSEC-2024-0436.html ; https://rustsec.org/advisories/RUSTSEC-2026-0192.html .
Kilitli tarama ayrı CI iş akışına eklendi. Uyarıları yok sayan advisory listesi eklenmedi. Yeni tarama ve Windows ters bağımlılık ağacı sonuçları henüz alınmadı. Scheduled workflow GitHub varsayılan dalında dosya yer aldığında çalışır; bu dal main'e birleştirilmeden periyodik çalışma garantisi yoktur. Şimdilik push/PR ve manuel tetik kullanılır (manuel tetik için GitHub varsayılan dal şartı geçerli olabilir).

Windows ters bağımlılık ağacı (CI 49742358067, job 153233793312): chrono doğrudan; paste Windows MSVC hedefinde bulunmuyor (tüm hedef lock dosyasında metal üzerinden); ttf-parser → owned_ttf_parser → ab_glyph → epaint → egui → eframe. Bakım uyarıları açık; Windows hedefi dışında paste'in durumu ayrıca değerlendirilmelidir.

Tarama kanıtı: 49742358178 job 153233793105, cargo-audit v0.23.0, 406 bağımlılık, 1651 advisory, exit başarı; üç unmaintained uyarısı devam ediyor. Uyarıların yok sayıldığına veya paketlerin güncellendiğine ilişkin iddia yok. Tarama aracının kendi kurulumunda yanked paket uyarıları da görüldü; bunlar uygulamanın kilit dosyasındaki güvenlik açığı olarak yorumlanmadı. Bakım geçişi ayrı regresyon gerektirir.

Üçüncü bağımsız denetim (33d7ac3): OSV Scanner v2.7.1 aynı lock üzerinde üç bakım uyarısını yeniden raporladı. 800f227 kalite işi Windows bağımlılık ağacını tekrar kontrol etti; bağımlılık güncellemesi yapılmadı. chrono doğrudan tarih/yerel saat/Retry-After kullanımı ve ttf-parser grafik/font zinciri için ayrı geçiş dalı, aynı testler ve fiziksel GUI kabulü gereklidir; sırf uyarıyı susturmak için sürüm değiştirilmez. paste Windows hedefinde bulunmuyor fakat tüm hedef lock uyarısı sürüyor.

93e88f1 kabul adayı lock dosyasını değiştirmedi. Üç bakım uyarısının açık kalması ayrı bir teknik borçtur; bağımlılık geçişi yeni lock/CI, gerçek GUI ve tarih/rapor kabulü gerektirir. Uyarılar bastırılmadı ve çözüldü denmedi.

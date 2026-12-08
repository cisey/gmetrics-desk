# GMetrics Desk

Google Analytics 4 (GA4), Google Search Console ve Google AdSense verilerini tek masaüstü penceresinde toplayan, önceki dönemle karşılaştıran, tablolar halinde gösteren ve CSV / Markdown formatında dışa aktaran kişisel analiz aracıdır.

## Özellikler

- **GA4 Raporları**: Özet, temiz/şüpheli trafik ayrımı, sayfalar, giriş sayfaları, kanallar, kaynak/ortam, ülke/şehir, cihaz/tarayıcı/OS, günlük ve saatlik kırılımlar, olaylar ve GA4 reklam geliri.
- **Search Console Raporları**: Özet, sorgular, sayfalar, sorgu+sayfa, ülke, cihaz ve günlük trend.
- **AdSense Raporları**: Özet, site bazlı kırılım, günlük, ülke, platform ve reklam birimi. İsteğe bağlı olarak belirli bir AdSense sitesine göre filtrelenebilir.
- **Birleşik Rapor (`AD+GA`)**: Temiz/şüpheli GA4 oturumlarını AdSense kazancıyla günlük olarak birleştirip 1000 temiz oturum başına kazancı hesaplar.
- **Dışa Aktarma**:
  - Tekil tablo için Türkçe Excel uyumlu (`;` ayraçlı, UTF-8 BOM) CSV kaydı.
  - Tüm tabloları tek seferde yapay zeka araçlarına veya arşivlemeye uygun Markdown (`.md`) raporu olarak aktarma.

## Gereksinimler

- Python 3.9+ (Tkinter dahil standart kurulum)
- `requirements.txt` içindeki Google API istemci kütüphaneleri

## Kurulum

1. **Google Cloud Console** üzerinden bir proje oluşturun ve şu API'leri etkinleştirin:
   - Google Analytics Data API
   - Google Analytics Admin API
   - Google Search Console API
   - AdSense Management API
2. **OAuth 2.0 İstemcisi (Masaüstü Uygulaması / Desktop App)** oluşturup JSON dosyasını indirin ve proje köküne `client_secret.json` adıyla kaydedin.
3. Bağımlılıkları kurun:
   - Windows'ta `kur.bat` dosyasına çift tıklayabilir veya terminalde şu komutu çalıştırabilirsiniz:
     ```bash
     pip install -r requirements.txt
     ```
   - İzole ortam için isteğe bağlı olarak sanal ortam (`.venv`) kullanabilirsiniz:
     ```bash
     python -m venv .venv
     .venv\Scripts\activate
     pip install -r requirements.txt
     ```

## Çalıştırma

- **Windows (konsolsuz pencere)**: `analytics_analiz.pyw` dosyasına çift tıklayın.
- **Tüm platformlar (Windows / macOS / Linux)**:
  ```bash
  python analytics_analiz.py
  ```

İlk çalıştırmada tarayıcı açılır ve Google hesabınızla okuma izinlerini onaylamanız istenir. Onay sonrasında `token.json` yerel klasöre kaydedilir.

## Trafik Filtresi (`Direct / Unassigned`)

`Trafik` menüsü yalnızca GA4 tablolarını etkiler. Varsayılan olarak `Direct` ve `Unassigned` kanalları şüpheli/otomatik trafik ayrımı için kullanılır; bu kanallar doğrudan gelen gerçek ziyaretçileri ve uygulama içi tarayıcıları da içerebileceğinden bir **filtre önayarı** olarak düşünülmelidir.

Hariç tutulacak kanalları değiştirmek isterseniz `ayarlar.json` dosyasına `excluded_channels` listesi ekleyebilirsiniz:

```json
{
  "excluded_channels": ["Direct", "Unassigned"]
}
```

## Testler

Birim testlerini çalıştırmak için:

```bash
python -m unittest discover -s tests -v
```

## Gizlilik ve Güvenlik Notu

`client_secret.json`, `token.json`, `ayarlar.json` ve `ciktilar/` klasörü kimlik bilgilerinizi ve sitelerinize ait verileri içerir. Bu dosyaları **asla paylaşmayın ve Git deposuna eklemeyin** (`.gitignore` içinde otomatik olarak hariç tutulmaktadır).

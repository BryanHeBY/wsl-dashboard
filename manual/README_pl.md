# WSL Pilot

<p align="center">
  <img src="../assets/logo/logo.png" width="128" height="128" alt="WSL Pilot Logo" />
</p>

WSL Pilot is based on [WSL Dashboard by owu](https://github.com/owu/wsl-dashboard). The original screenshots, community and donation links below come from the upstream project.

Nowoczesny, wydajny, lekki i oszczędny pulpit zarządzania instancjami WSL (Windows Subsystem for Linux). Zbudowany w Rust i Slint, zapewniający doskonałe natywne doświadczenie.


---

<p align="left">
  <a href="https://www.rust-lang.org" target="_blank"><img src="https://img.shields.io/badge/rust-v1.95+-orange.svg" alt="Rust" /></a>
  <a href="https://slint.dev" target="_blank"><img src="https://img.shields.io/badge/UI-Slint-blue.svg" alt="Slint" /></a>
  <a href="https://tokio.rs" target="_blank"><img src="https://img.shields.io/badge/Async-Tokio-000000.svg" alt="Tokio" /></a>
  <a href="https://github.com/microsoft/windows-rs" target="_blank"><img src="https://img.shields.io/badge/OS-Windows-0078D6.svg" alt="Windows" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue.svg" alt="License" /></a>
</p>

README I18N : [English](../README.md) | [简体中文](./README_zh_CN.md) | [繁體中文](./README_zh_TW.md) | [हिन्दी](./README_hi.md) | [Español](./README_es.md) | [Français](./README_fr.md) | [العربية](./README_ar.md) | [বাংলা](./README_bn.md) | [Português](./README_pt.md) | [Русский](./README_ru.md) | [اردو](./README_ur.md) | [Bahasa Indonesia](./README_id.md) | [Deutsch](./README_de.md) | [日本語](./README_ja.md) | [Türkçe](./README_tr.md) | [한국어](./README_ko.md) | [Italiano](./README_it.md) | [Nederlands](./README_nl.md) | [Svenska](./README_sv.md) | [Čeština](./README_cs.md) | [Ελληνικά](./README_el.md) | [Magyar](./README_hu.md) | [עברית](./README_he.md) | [Norsk](./README_no.md) | [Dansk](./README_da.md) | [Suomi](./README_fi.md) | [Slovenčina](./README_sk.md) | [Slovenščina](./README_sl.md) | [Íslenska](./README_is.md) | [Tiếng Việt](./README_vi.md) | [తెలుగు](./README_te.md) | [Basa Jawa](./README_jv.md) | [ภาษาไทย](./README_th.md) | [தமிழ்](./README_ta.md) | [Filipino](./README_fil.md) | [ਪੰਜਾਬੀ](./README_pa.md) | [Bahasa Melayu](./README_ms.md) | Polski | [Українська](./README_uk.md) | [فارسی](./README_fa.md) | [ಕನ್ನಡ](./README_kn.md) | [मराठी](./README_mr.md) | [Hausa](./README_ha.md) | [မြန်မာ](./README_my.md) | [Oʻzbek](./README_uz.md) | [Azərbaycan](./README_az.md) | [Cebuano](./README_ceb.md) | [മലയാളം](./README_ml.md) | [سنڌي](./README_sd.md) | [አማርኛ](./README_am.md)

---

## 📑 Spis treści
[🌍 Obsługiwane języki](#-obsługiwane-języki) | [🚀 Kluczowe funkcje i użytkowanie](#-kluczowe-funkcje-i-użytkowanie) | [🖼️ Zrzuty ekranu](#️-zrzuty-ekranu) | [📦 Instalacja](#-instalacja) | [📢 Oficjalne Grupy Społeczności](#-oficjalne-grupy-społeczności) | [❤️ Wsparcie projektu](#️-wsparcie-projektu) | [⭐️ Gwiazdka wsparcia](#️-gwiazdka-wsparcia) | [📄 Licencja](#-licencja)

---

## 🌍 Obsługiwane języki

Angielski, Chiński uproszczony, Chiński tradycyjny, Hindi, Hiszpański, Francuski, Arabski, Bengalski, Portugalski, Rosyjski, Urdu, Indonezyjski, Niemiecki, Japoński, Turecki, Koreański, Włoski, Holenderski, Szwedzki, Czeski, Grecki, Węgierski, Hebrajski, Norweski, Duński, Fiński, Słowacki, Słoweński, Islandzki, Wietnamski, Telugu, Jawajski, Tajski, Tamil, Filipiński, Pendżabski, Malajski, Polski, Ukraiński, Perski, Kannada, Marathi, Hausa, Birmański, Uzbecki, Azerski, Cebuano, Malajalam, Sindhi, Amharski

<p align="left">
  <img src="../assets/flags/us.svg" width="32" title="Angielski" alt="Angielski" />
  <img src="../assets/flags/cn.svg" width="32" title="Chiński uproszczony" alt="Chiński uproszczony" />
  <img src="../assets/flags/tw.svg" width="32" title="Chiński tradycyjny" alt="Chiński tradycyjny" />
  <img src="../assets/flags/in.svg" width="32" title="Hindi" alt="Hindi" />
  <img src="../assets/flags/es.svg" width="32" title="Hiszpański" alt="Hiszpański" />
  <img src="../assets/flags/fr.svg" width="32" title="Francuski" alt="Francuski" />
  <img src="../assets/flags/sa.svg" width="32" title="Arabski" alt="Arabski" />
  <img src="../assets/flags/bd.svg" width="32" title="Bengalski" alt="Bengalski" />
  <img src="../assets/flags/pt.svg" width="32" title="Portugalski" alt="Portugalski" />
  <img src="../assets/flags/ru.svg" width="32" title="Rosyjski" alt="Rosyjski" />
  <img src="../assets/flags/pk.svg" width="32" title="Urdu" alt="Urdu" />
  <img src="../assets/flags/id.svg" width="32" title="Indonezyjski" alt="Indonezyjski" />
  <img src="../assets/flags/de.svg" width="32" title="Niemiecki" alt="Niemiecki" />
  <img src="../assets/flags/jp.svg" width="32" title="Japoński" alt="Japoński" />
  <img src="../assets/flags/tr.svg" width="32" title="Turecki" alt="Turecki" />
  <img src="../assets/flags/kr.svg" width="32" title="Koreański" alt="Koreański" />
  <img src="../assets/flags/it.svg" width="32" title="Włoski" alt="Włoski" />
  <img src="../assets/flags/nl.svg" width="32" title="Holenderski" alt="Holenderski" />
  <img src="../assets/flags/se.svg" width="32" title="Szwedzki" alt="Szwedzki" />
  <img src="../assets/flags/cz.svg" width="32" title="Czeski" alt="Czeski" />
  <img src="../assets/flags/gr.svg" width="32" title="Grecki" alt="Grecki" />
  <img src="../assets/flags/hu.svg" width="32" title="Węgierski" alt="Węgierski" />
  <img src="../assets/flags/il.svg" width="32" title="Hebrajski" alt="Hebrajski" />
  <img src="../assets/flags/no.svg" width="32" title="Norweski" alt="Norweski" />
  <img src="../assets/flags/dk.svg" width="32" title="Duński" alt="Duński" />
  <img src="../assets/flags/fi.svg" width="32" title="Fiński" alt="Fiński" />
  <img src="../assets/flags/sk.svg" width="32" title="Słowacki" alt="Słowacki" />
  <img src="../assets/flags/si.svg" width="32" title="Słoweński" alt="Słoweński" />
  <img src="../assets/flags/is.svg" width="32" title="Islandzki" alt="Islandzki" />
  <img src="../assets/flags/vn.svg" width="32" title="Wietnamski" alt="Wietnamski" />
  <img src="../assets/flags/in.svg" width="32" title="Telugu" alt="Telugu" />
  <img src="../assets/flags/id.svg" width="32" title="Javanese" alt="Javanese" />
  <img src="../assets/flags/th.svg" width="32" title="Tajski" alt="Tajski" />
  <img src="../assets/flags/in.svg" width="32" title="Tamil" alt="Tamil" />
  <img src="../assets/flags/ph.svg" width="32" title="Filipiński" alt="Filipiński" />
  <img src="../assets/flags/pk.svg" width="32" title="Punjabi" alt="Punjabi" />
  <img src="../assets/flags/my.svg" width="32" title="Malajski" alt="Malajski" />
  <img src="../assets/flags/pl.svg" width="32" title="Polski" alt="Polski" />
  <img src="../assets/flags/ua.svg" width="32" title="Ukraiński" alt="Ukraiński" />
  <img src="../assets/flags/ir.svg" width="32" title="Perski" alt="Perski" />
  <img src="../assets/flags/in.svg" width="32" title="Kannada" alt="Kannada" />
  <img src="../assets/flags/in.svg" width="32" title="Marathi" alt="Marathi" />
  <img src="../assets/flags/ng.svg" width="32" title="Hausa" alt="Hausa" />
  <img src="../assets/flags/mm.svg" width="32" title="Burmese" alt="Burmese" />
  <img src="../assets/flags/uz.svg" width="32" title="Uzbek" alt="Uzbek" />
  <img src="../assets/flags/az.svg" width="32" title="Azerbaijani" alt="Azerbaijani" />
  <img src="../assets/flags/ph.svg" width="32" title="Cebuano" alt="Cebuano" />
  <img src="../assets/flags/in.svg" width="32" title="Malayalam" alt="Malayalam" />
  <img src="../assets/flags/pk.svg" width="32" title="Sindhi" alt="Sindhi" />
  <img src="../assets/flags/et.svg" width="32" title="Amharic" alt="Amharic" />
</p>

## 🚀 Kluczowe funkcje i użytkowanie

- **Nowoczesny natywny interfejs**: Intuicyjne GUI z obsługą trybu ciemnego/jasnego, płynne animacje i wydajne renderowanie napędzane przez **Skia**.
- **Integracja z tacą systemową**: Pełne wsparcie tacy systemowej, podwójne kliknięcie do pokazania/ukrycia oraz w pełni funkcjonalne menu kontekstowe.
- **Inteligentne uruchamianie**: Obsługa autostartu, minimalizacji do tacy (cichy start z parametrem `/silent`) oraz automatycznego wyłączania dystrybucji przy zamknięciu.
- **Harmonogram zadań**: Elastyczne zarządzanie harmonogramem zadań, wspierające automatyczne wykonywanie skryptów i poleceń w instancjach WSL o określonych porach lub interwałach dla zautomatyzowanych operacji.
- **Kompleksowa kontrola instancji**: Uruchamianie, zatrzymywanie, wymuszanie zatrzymania i wyrejestrowanie jednym kliknięciem. Monitorowanie statusu w czasie rzeczywistym, szczegółowe informacje o użyciu dysku i lokalizacji plików.
- **Zarządzanie dystrybucjami**: Ustawianie jako domyślnej, migracja fizyczna (przenoszenie VHDX na inny dysk) oraz eksport/klonowanie do `.tar` lub `.tar.gz`.
- **Montowanie dysków**: Bezpośrednie montowanie i zarządzanie wirtualnymi dyskami VHDX instancji WSL, obsługa montowania, odmontowywania i operacji zarządzania dyskami, ułatwiające przesyłanie plików między hostem a WSL.
- **Szybka integracja**: Otwieranie terminala, VS Code lub eksploratora plików jednym kliknięciem, z obsługą niestandardowych katalogów roboczych i skryptów uruchomieniowych.
- **Instalacja dystrybucji**: Instaluj dystrybucje Linuxa przez Microsoft Store, GitHub, pliki lokalne (RootFS/VHDX) lub lustra online (z automatycznym testem prędkości wyboru najszybszego lustra i wbudowanym asystentem pobierania RootFS).
- **Globalne bezpieczeństwo**: Mutexy zapewniające bezpieczeństwo jednoczesnych operacji migracji/kopii zapasowych oraz automatyczne czyszczenie pakietów Appx przy usuwaniu.
- **Ekstremalnie niskie zużycie pamięci**: Wysoce zoptymalizowana efektywność zasobów. Cichy start (taca systemowa) zużywa tylko około **12MB** pamięci, a tryb okienkowy około **20MB**.
- **Zaawansowane zarządzanie siecią**: Bezproblemowe zarządzanie przekierowaniem portów (automatyczne tworzenie reguł zapory sieciowej) oraz globalną konfiguracją proxy HTTP dla zunifikowanego doświadczenia połączenia.
- **Zarządzanie urządzeniami USB**: Głęboka integracja z `usbipd-win`, umożliwiająca łatwe wiązanie, dołączanie i zarządzanie lokalnymi urządzeniami USB dla wszystkich instancji WSL bezpośrednio z interfejsu pulpitu.
- **Konfiguracja i logi**: W Ustawieniach zarządzaj katalogiem instalacji, katalogiem i poziomem logów, językiem UI, trybem ciemnym, częstotliwością aktualizacji, autostartem i zachowaniem przy zamknięciu oraz paskiem bocznym.
- **Utrzymanie dystrybucji w działaniu**: Jedno kliknięcie „Uruchom" utrzymuje dystrybucję w działaniu zamiast zamykania po ~60 s bezczynności; można też włączyć „Uruchamiaj tę dystrybucję przy starcie Windows".
- **Globalne skróty**: Ustaw globalne skróty do pokazywania/ukrywania okna głównego lub natychmiastowego otwierania terminala wybranej dystrybucji.


## 🖼️ Zrzuty ekranu
<p align="center">
  <img src="../assets/screenshot/home.png" width="48%" />
  <img src="../assets/screenshot/home-dark.png" width="48%" />
</p>

Chcesz zobaczyć pulpit w działaniu? Odwiedź [oficjalną stronę internetową](https://www.wslui.com/), aby zobaczyć pełną galerię zrzutów ekranu.

## 📦 Instalacja

[WSL Pilot · Windows x64](https://github.com/BryanHeBY/wsl-pilot/releases) · [Build from source](../README.md#-installation)

## 📢 Oficjalne Grupy Społeczności

Zapraszamy do oficjalnych grup społeczności WSL UI! Dołącz do naszych kanałów, aby dyskutować porady dotyczące użytkowania, zgłaszać problemy, uzyskiwać najnowsze aktualizacje i łączyć się z deweloperami oraz innymi użytkownikami.

<div align="center">

| Globalna Grupa (Telegram) | Chińska Grupa (WeChat) |
| :---: | :---: |
| <img src="https://cdn1.wslui.com/static/images/group/group-telegram.png" width="240" alt="Telegram Group QR Code" /> | <img src="https://cdn1.wslui.com/static/images/group/group-wechat.png" width="240" alt="WeChat Group QR Code" /> |
| Skanuj, aby dołączyć | Skanuj, aby dołączyć |

</div>


## ❤️ Wsparcie projektu

- Ten projekt jest na licencji GPL-3.0 i jest dostępny bezpłatnie dla wszystkich użytkowników.
- Od rozwoju funkcji, codziennych testów po poprawki błędów — cała praca wykonywana jest w wolnym czasie. Droga open source nie jest łatwa do przejścia w pojedynkę. Twoje uznanie i wsparcie daje projektowi siłę do dalszego rozwoju.
- Jeśli to narzędzie naprawdę Ci pomogło, rozważ wsparcie. Wszystkie darowizny przeznaczane są na koszty serwera, rozwój wersji i udoskonalanie funkcji, aby projekt był na bieżąco aktualizowany i stabilnie się rozwijał.
- Każda mała życzliwość jest promieniem gwiazdy. Jeszcze raz dziękujemy za Twoje zrozumienie i hojność! [Odwiedź naszą stronę darowizn](https://www.wslui.com/donate/).


## ⭐️ Gwiazdka wsparcia

Jeśli uważasz, że ten projekt jest pomocny, będę wdzięczny za gwiazdkę na GitHubie. Twoje wsparcie pomoże projektowi dotrzeć do szerszego grona użytkowników i jest bardzo doceniane. To właśnie ta motywacja napędza mnie do ciągłego rozwoju.


## 📄 Licencja

Ten projekt jest udostępniony na licencji GPL-3.0 – szczegóły w pliku [LICENSE](../LICENSE).

# WSL Pilot

<p align="center">
  <img src="../assets/logo/logo.png" width="128" height="128" alt="WSL Pilot Logo" />
</p>

WSL Pilot is based on [WSL Dashboard by owu](https://github.com/owu/wsl-dashboard). The original screenshots, community and donation links below come from the upstream project.

WSL (Windows Subsystem for Linux) ထိန်းချုပ်မှု Dashboard သစ်၊ စွမ်းဆောင်ရည်မြင့်၊ ပေါ့ပါးပြီး မမ်မိုရီသုံးစွဲမှုနည်းပါးသော။ Rust နှင့် Slint ဖြင့်တည်ဆောက်ထားပြီး အကောင်းဆုံး native အတွေ့အကြုံကို ပေးအပ်ပါသည်။


---

<p align="left">
  <a href="https://www.rust-lang.org" target="_blank"><img src="https://img.shields.io/badge/rust-v1.95+-orange.svg" alt="Rust" /></a>
  <a href="https://slint.dev" target="_blank"><img src="https://img.shields.io/badge/UI-Slint-blue.svg" alt="Slint" /></a>
  <a href="https://tokio.rs" target="_blank"><img src="https://img.shields.io/badge/Async-Tokio-000000.svg" alt="Tokio" /></a>
  <a href="https://github.com/microsoft/windows-rs" target="_blank"><img src="https://img.shields.io/badge/OS-Windows-0078D6.svg" alt="Windows" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue.svg" alt="License" /></a>
</p>

README I18N :  [English](../README.md) | [简体中文](./README_zh_CN.md) | [繁體中文](./README_zh_TW.md) | [हिन्दी](./README_hi.md) | [Español](./README_es.md) | [Français](./README_fr.md) | [العربية](./README_ar.md) | [বাংলা](./README_bn.md) | [Português](./README_pt.md) | [Русский](./README_ru.md) | [اردو](./README_ur.md) | [Bahasa Indonesia](./README_id.md) | [Deutsch](./README_de.md) | [日本語](./README_ja.md) | [Türkçe](./README_tr.md) | [한국어](./README_ko.md) | [Italiano](./README_it.md) | [Nederlands](./README_nl.md) | [Svenska](./README_sv.md) | [Čeština](./README_cs.md) | [Ελληνικά](./README_el.md) | [Magyar](./README_hu.md) | [עברית](./README_he.md) | [Norsk](./README_no.md) | [Dansk](./README_da.md) | [Suomi](./README_fi.md) | [Slovenčina](./README_sk.md) | [Slovenščina](./README_sl.md) | [Íslenska](./README_is.md) | [Tiếng Việt](./README_vi.md) | [తెలుగు](./README_te.md) | [Basa Jawa](./README_jv.md) | [ภาษาไทย](./README_th.md) | [தமிழ்](./README_ta.md) | [Filipino](./README_fil.md) | [ਪੰਜਾਬੀ](./README_pa.md) | [Bahasa Melayu](./README_ms.md) | [Polski](./README_pl.md) | [Українська](./README_uk.md) | [فارسی](./README_fa.md) | [ಕನ್ನಡ](./README_kn.md) | [मराठी](./README_mr.md) | [Hausa](./README_ha.md) | မြန်မာ | [Oʻzbek](./README_uz.md) | [Azərbaycan](./README_az.md) | [Cebuano](./README_ceb.md) | [മലയാളം](./README_ml.md) | [سنڌي](./README_sd.md) | [አማርኛ](./README_am.md)

---

## 📑 မာတိကာ
[🌍 ဘာသာစကား ပံ့ပိုးမှု](#-ဘာသာစကား-ပံ့ပိုးမှု) | [🚀 အဓိကလုပ်ဆောင်ချက်များနှင့် အသုံးပြုပုံ](#-အဓိကလုပ်ဆောင်ချက်များနှင့်-အသုံးပြုပုံ) | [🖼️ ဆော့ဖ်ဝဲ မျက်နှာပြင်ရိုက်ချက်များ](#️-ဆော့ဖ်ဝဲ-မျက်နှာပြင်ရိုက်ချက်များ) | [📦 ထည့်သွင်းမှု လမ်းညွှန်](#-ထည့်သွင်းမှု-လမ်းညွှန်) | [📢 တရားဝင့် လူမဆှဲ အုပ့်စု](#-တရားဝင့်-လူမဆှဲ-အုပ့်စု) | [❤️ ဤစီမံကိန်းကို ပံ့ပိုးပါ](#️-ဤစီမံကိန်းကို-ပံ့ပိုးပါ) | [⭐️ ချစ်ခြင်းဖြင့်](#️-ချစ်ခြင်းဖြင့်) | [📄 အိုင်ပင်းဆို့စ် လိုင်စင်](#-အိုင်ပင်းဆို့စ်-လိုင်စင်)

---

## 🌍 ဘာသာစကား ပံ့ပိုးမှု

အင်္ဂလိပ်၊ ရိုးရှင်းတရုတ်၊ ရိုးရာတရုတ်၊ ဟိန္ဒီ၊ စပိန်၊ ပြင်သစ်၊ အာရဗီ၊ ဘင်္ဂါလီ၊ ပေါ်တူဂီ၊ ရုရှ၊ အူရဒူ၊ အင်ဒိုနီးရှား၊ ဂျာမန်၊ ဂျပန်၊ တူရကီ၊ ကိုရီးယား၊ အီတလီ၊ ဒတ်ခ်ျ၊ ဆွီဒင်၊ ချက်၊ ဂရိ၊ ဟန်ဂေရီ၊ ဟီဘရူး၊ နော်ဝေ၊ ဒိန်းမတ်၊ ဖင်လန်၊ ဆလိုဗက်၊ ဆလိုဗေးနီးယား၊ အိုက်စလန်၊ ဗီယက်နမ်၊ တယ်လီဂူ၊ ဂျာဗား၊ ထိုင်း၊ တမီးလ်၊ ဖိလစ်ပိုင်၊ ပန်ချာပီ၊ မလေး၊ ပိုလန်၊ ယူကရိန်း၊ ပါရှန်၊ ကန္နာဒါ၊ မာရသီ၊ ဟော်စာ၊ မြန်မာ၊ ဥဇဘက်၊ အဇာဘိုင်ဂျန်၊ ဆီဘူအာနို၊ မလာယာလမ်၊ ဆင်ဒီ၊ အမ်ဟာရစ်

<p align="left">
  <img src="../assets/flags/us.svg" width="32" title="အင်္ဂလိပ်" alt="အင်္ဂလိပ်" />
  <img src="../assets/flags/cn.svg" width="32" title="ရိုးရှင်းတရုတ်" alt="ရိုးရှင်းတရုတ်" />
  <img src="../assets/flags/tw.svg" width="32" title="ရိုးရာတရုတ်" alt="ရိုးရာတရုတ်" />
  <img src="../assets/flags/in.svg" width="32" title="ဟိန္ဒီ" alt="ဟိန္ဒီ" />
  <img src="../assets/flags/es.svg" width="32" title="စပိန်" alt="စပိန်" />
  <img src="../assets/flags/fr.svg" width="32" title="ပြင်သစ်" alt="ပြင်သစ်" />
  <img src="../assets/flags/sa.svg" width="32" title="အာရဗီ" alt="အာရဗီ" />
  <img src="../assets/flags/bd.svg" width="32" title="ဘင်္ဂါလီ" alt="ဘင်္ဂါလီ" />
  <img src="../assets/flags/pt.svg" width="32" title="ပေါ်တူဂီ" alt="ပေါ်တူဂီ" />
  <img src="../assets/flags/ru.svg" width="32" title="ရုရှ" alt="ရုရှ" />
  <img src="../assets/flags/pk.svg" width="32" title="အူရဒူ" alt="အူရဒူ" />
  <img src="../assets/flags/id.svg" width="32" title="အင်ဒိုနီးရှား" alt="အင်ဒိုနီးရှား" />
  <img src="../assets/flags/de.svg" width="32" title="ဂျာမန်" alt="ဂျာမန်" />
  <img src="../assets/flags/jp.svg" width="32" title="ဂျပန်" alt="ဂျပန်" />
  <img src="../assets/flags/tr.svg" width="32" title="တူရကီ" alt="တူရကီ" />
  <img src="../assets/flags/kr.svg" width="32" title="ကိုရီးယား" alt="ကိုရီးယား" />
  <img src="../assets/flags/it.svg" width="32" title="အီတလီ" alt="အီတလီ" />
  <img src="../assets/flags/nl.svg" width="32" title="ဒတ်ခ်ျ" alt="ဒတ်ခ်ျ" />
  <img src="../assets/flags/se.svg" width="32" title="ဆွီဒင်" alt="ဆွီဒင်" />
  <img src="../assets/flags/cz.svg" width="32" title="ချက်" alt="ချက်" />
  <img src="../assets/flags/gr.svg" width="32" title="ဂရိ" alt="ဂရိ" />
  <img src="../assets/flags/hu.svg" width="32" title="ဟန်ဂေရီ" alt="ဟန်ဂေရီ" />
  <img src="../assets/flags/il.svg" width="32" title="ဟီဘရူး" alt="ဟီဘရူး" />
  <img src="../assets/flags/no.svg" width="32" title="နော်ဝေ" alt="နော်ဝေ" />
  <img src="../assets/flags/dk.svg" width="32" title="ဒိန်းမတ်" alt="ဒိန်းမတ်" />
  <img src="../assets/flags/fi.svg" width="32" title="ဖင်လန်" alt="ဖင်လန်" />
  <img src="../assets/flags/sk.svg" width="32" title="ဆလိုဗက်" alt="ဆလိုဗက်" />
  <img src="../assets/flags/si.svg" width="32" title="ဆလိုဗေးနီးယား" alt="ဆလိုဗေးနီးယား" />
  <img src="../assets/flags/is.svg" width="32" title="အိုက်စလန်" alt="အိုက်စလန်" />
  <img src="../assets/flags/vn.svg" width="32" title="Vietnamese" alt="Vietnamese" />
  <img src="../assets/flags/in.svg" width="32" title="Telugu" alt="Telugu" />
  <img src="../assets/flags/id.svg" width="32" title="Javanese" alt="Javanese" />
  <img src="../assets/flags/th.svg" width="32" title="Thai" alt="Thai" />
  <img src="../assets/flags/in.svg" width="32" title="Tamil" alt="Tamil" />
  <img src="../assets/flags/ph.svg" width="32" title="Filipino" alt="Filipino" />
  <img src="../assets/flags/pk.svg" width="32" title="Punjabi" alt="Punjabi" />
  <img src="../assets/flags/my.svg" width="32" title="Malay" alt="Malay" />
  <img src="../assets/flags/pl.svg" width="32" title="Polish" alt="Polish" />
  <img src="../assets/flags/ua.svg" width="32" title="Ukrainian" alt="Ukrainian" />
  <img src="../assets/flags/ir.svg" width="32" title="Persian" alt="Persian" />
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

## 🚀 အဓိကလုပ်ဆောင်ချက်များနှင့် အသုံးပြုပုံ

- **ခေတ်မီ Native UI**: မှောင်/လင်း မုဒ်၊ ချောမွေ့သော animation များဖြင့် ရိုးရှင်းသော GUI၊ **Skia** ဖြင့် မြင့်မားသော စွမ်းဆောင်ရည် rendering။
- **System Tray ပေါင်းစည်းမှု**: tray အပြည့်အစုံ ပံ့ပိုးမှု၊ နှစ်ချက်နှိပ်၍ ပြ/ဝှက် ပြောင်းလဲခြင်းနှင့် လုပ်ဆောင်ချက်ပြည့်စုံသော ညာဖက်ကလစ် မီနူး။
- **ဉာဏ်ရည်ထက်မြက်သော စတင်ခြင်း**: ဘုတ်တက်စတင်ခြင်း၊ tray သို့ အသေးငယ်ဆုံးချခြင်း (`/silent` parameter ဖြင့် အသံမထွက်ဘဲ စတင်ခြင်း)၊ ထွက်သည့်အခါ distro ကို အလိုအလျောက် ပိတ်ခြင်း။
- **အလုပ်ချိန်ဇယား**: WSL instance များတွင် သတ်မှတ်ထားသော အချိန် သို့မဟုတ် ကြားကာလများတွင် script များနှင့် command များကို အလိုအလျောက် လုပ်ဆောင်ပေးသော လိုက်လျောညီထွေရှိသည့် အလုပ်ချိန်ဇယား စီမံခန့်ခွဲမှု။
- **အပြည့်အစုံ ထိန်းချုပ်မှု**: တစ်ချက်နှိပ်၍ စတင်ခြင်း၊ ရပ်တန့်ခြင်း၊ အဆုံးသတ်ခြင်းနှင့် မှတ်ပုံတင်ဖျက်သိမ်းခြင်း။ အချိန်နှင့်တပြေးညီ အခြေအနေ စောင့်ကြည့်ခြင်း၊ disk သုံးစွဲမှုနှင့် ဖိုင်တည်နေရာ ကြည့်ရှုခြင်း။
- **Distro စီမံခန့်ခွဲမှု**: မူလအဖြစ်သတ်မှတ်ခြင်း၊ ရုပ်ပိုင်းဆိုင်ရာ ပြောင်းရွှေ့ခြင်း (VHDX ကို အခြား disk သို့ ရွှေ့ခြင်း)၊ ထုတ်ယူခြင်း/ကူးယူခြင်း `.tar` သို့မဟုတ် `.tar.gz` အဖြစ်။
- **ဒစ်ခ် တပ်ဆင်ခြင်း**: WSL instance VHDX virtual disk များကို တိုက်ရိုက် mount လုပ်ပြီး စီမံခန့်ခွဲခြင်း၊ mount, unmount နှင့် disk စီမံခန့်ခွဲမှု လုပ်ဆောင်ချက်များကို ပံ့ပိုးပေးကာ host နှင့် WSL အကြား ဖိုင်များ လွှဲပြောင်းရန် လွယ်ကူစေသည်။
- **လျင်မြန်စွာ ပေါင်းစည်းခြင်း**: terminal၊ VS Code သို့မဟုတ် File Explorer သို့ တစ်ချက်နှိပ်၍ ဝင်ရောက်ခြင်း၊ စိတ်ကြိုက် လုပ်ငန်းလမ်းညွှန်နှင့် စတင်ခြင်း script hook များ ပံ့ပိုးခြင်း။
- **ဒစ်စထရို ထည့်သွင်းခြင်း**: Microsoft Store၊ GitHub၊ ဒေသခံဖိုင်များ (RootFS/VHDX) သို့မဟုတ် အွန်လိုင်း မှန်များမှတစ်ဆင့် Linux ဖြန့်ဝေမှုများကို ထည့်သွင်းပါ (အမြန်ဆုံး မှန်ကို ရွေးချယ်ရန် အလိုအလျောက် အမြန်နှုန်း စမ်းသပ်မှုနှင့် တည်ဆောက်ထားသော RootFS ဒေါင်းလုဒ် ကူညီသူ)။
- **ကမ္ဘာလုံးဆိုင်ရာ လုံခြုံရေး**: mutex ကို အသုံးပြု၍ တစ်ပြိုင်နက် ပြောင်းရွှေ့/အရန်သိမ်းဆည်းမှုများ၏ လုံခြုံရေးကို သေချာစေခြင်း၊ ဖယ်ရှားသည့်အခါ Appx package များကို အလိုအလျောက် ရှင်းလင်းခြင်း။
- **မမ်မိုရီ သုံးစွဲမှု အလွန်နည်းပါးခြင်း**: အလွန်ကောင်းမွန်စွာ optimize လုပ်ထားသော အရင်းအမြစ် ထိရောက်မှု။ အသံမထွက်ဘဲ စတင်ခြင်း (system tray) သည် **12MB** မမ်မိုရီသာ သုံးစွဲပြီး window မုဒ်တွင် **20MB** သုံးစွဲသည်။
- **အဆင့်မြင့် ကွန်ရက် စီမံခန့်ခွဲမှု**: port forwarding (firewall စည်းမျဉ်းများကို အလိုအလျောက် ဖန်တီးခြင်း) နှင့် global HTTP proxy configuration ကို ချောမွေ့စွာ စီမံခန့်ခွဲခြင်း။
- **USB စက်ပစ္စည်း စီမံခန့်ခွဲမှု**: `usbipd-win` နှင့် နက်ရှိုင်းစွာ ပေါင်းစည်းခြင်း၊ WSL instance အားလုံးအတွက် dashboard UI တွင် local USB စက်ပစ္စည်းများကို bind၊ attach နှင့် စီမံခန့်ခွဲမှု လုပ်ဆောင်ချက်များ ပြုလုပ်နိုင်သည်။
- **ဖွဲ့စည်းမှုနှင့် မှတ်တမ်းများ**: ဆက်တင်များမှ မူရင်းထည့်သွင်းဖိုလ်ဒါ၊ မှတ်တမ်းဖိုလ်ဒါနှင့် အဆင့်၊ UI ဘာသာစကား၊ အမှောင်မုဒ်၊ အပ်ဒိတ်စစ်ဆေးမှု အကြိမ်ရေ၊ အလိုအလျောက်စတင်မှုနှင့် ပိတ်သည့်အပြုအမူ၊ နှင့် ဘေးဘားကို စီမံပါ။
- **ဒစ်စထရိုကို ဆက်လက်အသုံးပြုနိုင်ရန်**: «စတင်» ကို တစ်ချက်နှိပ်ပါက ~၆၀ စက္ကန့် အနားယူပြီးနောက် အလိုအလျောက်ပိတ်မည့်အစား ဆက်လက်လည်ပတ်နေမည်။ «Windows စတင်ချိန် ဤဒစ်စထရိုကို စတင်ပါ» ကိုလည်း ဖွင့်နိုင်သည်။
- **ဂလိုဘယ် ကီးစ်ဖြတ်လမ်းများ**: ပင်မဝင်းဒိုးကို ပြ/ဖျောက် သို့မဟုတ် ဒစ်စထရိုတစ်ခု၏ တာမင်နယ်ကို ချက်ချင်းဖွင့်ရန် ဂလိုဘယ်ဖြတ်လမ်းများ သတ်မှတ်ပါ။


## 🖼️ ဆော့ဖ်ဝဲ မျက်နှာပြင်ရိုက်ချက်များ
<p align="center">
  <img src="../assets/screenshot/home.png" width="48%" />
  <img src="../assets/screenshot/home-dark.png" width="48%" />
</p>

ဒက်ရှ်ဘုတ် အလုပ်လုပ်နေသည်ကို ကြည့်လိုပါသလား။ အပြည့်အစုံ ဖန်သားပြင်ဓာတ်ပုံပြခန်းအတွက် [တရားဝင် ဝဘ်ဆိုက်](https://www.wslui.com/) သို့ သွားပါ။

## 📦 ထည့်သွင်းမှု လမ်းညွှန်

[WSL Pilot · Windows x64](https://github.com/BryanHeBY/wsl-pilot/releases) · [Build from source](../README.md#-installation)

## 📢 တရားဝင့် လူမဆှဲ အုပ့်စု

WSL UI တရားဝင့် လူမဆှဲ အုပ့်စုမှာ ကြိုမှိုက့်ပင့်ဆိုပါသည့်! အသုံးပြုနည့်း အကြံဉာဏ့်မည့်းကို ဆြေးနြေးရန့်, ပြဿနာမည့်းကို အသိပေးရန့်, နန့်နှုတ့်စားရန့် နှင့် ဖြုံ့်ဖြိုးသုးမည့်းနှင့် အခြား အသုံးပြုသုးမည့်းနှင့် ချိတ့်ဆက့်ရန့် ကျှူန့်ပြုတိုင့်း၏ မကှုံးင့်းရန့် ဝင့်ပါ။

<div align="center">

| ကမ္ဘာ့ အုပ့်စု (Telegram) | တရုတ့် အုပ့်စု (WeChat) |
| :---: | :---: |
| <img src="https://cdn1.wslui.com/static/images/group/group-telegram.png" width="240" alt="Telegram Group QR Code" /> | <img src="https://cdn1.wslui.com/static/images/group/group-wechat.png" width="240" alt="WeChat Group QR Code" /> |
| ဝင့်ရန့် စကန့်နာ ပြုပါ | ဝင့်ရန့် စကန့်နာ ပြုပါ |

</div>


## ❤️ ဤစီမံကိန်းကို ပံ့ပိုးပါ

- ဤစီမံကိန်းသည် GPL-3.0 open source license ကို အသုံးပြုထားပြီး အသုံးပြုသူအားလုံးအတွက် အခမဲ့ဖြစ်သည်။
- Feature development မှ daily testing နှင့် bug fixes အထိ လုပ်ငန်းအားလုံးသည် အားလပ်ချိန်မှလာသည်။ Open source လမ်းကြောင်းသည် တစ်ယောက်တည်းလျှောက်ရန် မလွယ်ကူပါ၊ သင့်အသိအမှတ်ပြုမှုနှင့် ပံ့ပိုးမှုသည် စီမံကိန်း ဆက်လက်ရှင်သန်ရန် အင်အားဖြစ်သည်။
- ဤကိရိယာက သင့်ကို အမှန်တကယ် ကူညီသည်ဟု ခံစားရပါက ကူညီပါ။ လှူဒါန်းမှုအားလုံးကို server ကုန်ကျစရိတ်၊ version iteration နှင့် feature optimization အတွက် အသုံးပြုမည်ဖြစ်ပြီး စီမံကိန်း ဆက်လက် update ဖြစ်စေမည်။
- ကောင်းသောအရာ အနည်းငယ်သည် ကြယ်များဖြစ်သည်။ သင့်နားလည်မှုနှင့် ရက်ရောမှုအတွက် ထပ်မံကျေးဇူးတင်ပါသည်! [ကျွန်ုပ်တို့၏ လှူဒါန်းမှု စာမျက်နှာကို ဝင်ကြည့်ပါ](https://www.wslui.com/donate/).


## ⭐️ ချစ်ခြင်းဖြင့်

ဤစီမံကိန်းက သင့်ကို ကူညီသည်ဟု ခံစားရပါက GitHub တွင် star တစ်ပွင့် ပေးနိုင်ပါက ကျေးဇူးတင်ပါမည်။ သင့်အသိအမှတ်ပြုမှုက စီမံကိန်းကို ပိုမိုကျယ်ပြန့်သော အသုံးပြုသူများထံ ရောက်ရှိစေမည်ဖြစ်ပြီး ကျေးဇူးတင်ပါသည်။ ဤအားပေးမှုကပင် ကျွန်ုပ်ကို ဆက်လက်လုပ်ဆောင်စေသည်။


## 📄 အိုင်ပင်းဆို့စ် လိုင်စင်

ဤစီမံကိန်းကို GPL-3.0 license ဖြင့် ခွင့်ပြုထားသည် – အသေးစိတ်အတွက် [LICENSE](../LICENSE) ဖိုင်ကို ကြည့်ရှုပါ။

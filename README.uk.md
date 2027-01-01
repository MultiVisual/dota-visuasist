<div align="center">

<img src="src-tauri/icons/128x128@2x.png" alt="Логотип Dota VisuAsist" width="128" />

# Dota VisuAsist

**Компаньйон для Dota 2 без інжекцій: розумні підказки на драфті, розпізнавання піків з екрану, прозорий оверлей поверх гри, таймери карти та зимове оформлення.**

[![English](https://img.shields.io/badge/lang-English-1E1F26?style=flat-square)](README.md)
[![Українська](https://img.shields.io/badge/lang-%D0%A3%D0%BA%D1%80%D0%B0%D1%97%D0%BD%D1%81%D1%8C%D0%BA%D0%B0-FF387C?style=flat-square)](README.uk.md)
[![Русский](https://img.shields.io/badge/lang-%D0%A0%D1%83%D1%81%D1%81%D0%BA%D0%B8%D0%B9-1E1F26?style=flat-square)](README.ru.md)

<p>
  <a href="https://github.com/MultiVisual/dota-visuasist/releases/latest"><img src="https://img.shields.io/github/v/release/MultiVisual/dota-visuasist?style=for-the-badge&color=FF387C&label=%D0%A0%D0%95%D0%9B%D0%86%D0%97" alt="Останній реліз" /></a>
  <img src="https://img.shields.io/badge/%D0%A1%D1%82%D0%B0%D1%82%D1%83%D1%81-%D0%90%D0%BB%D1%8C%D1%84%D0%B0_(%D1%94_%D0%B1%D0%B0%D0%B3%D0%B8)-F59E0B?style=for-the-badge" alt="Статус Альфа" />
  <a href="https://github.com/MultiVisual/dota-visuasist/releases"><img src="https://img.shields.io/github/downloads/MultiVisual/dota-visuasist/total?style=for-the-badge&color=FFB03A&label=%D0%97%D0%90%D0%92%D0%90%D0%9D%D0%A2%D0%90%D0%96%D0%95%D0%9D%D0%AC" alt="Завантаження" /></a>
  <img src="https://img.shields.io/badge/%D0%9B%D1%96%D1%86%D0%B5%D0%BD%D0%B7%D1%96%D1%8F-All_Rights_Reserved-1E1F26?style=for-the-badge" alt="Ліцензія" />
  <img src="https://img.shields.io/badge/%D0%9F%D0%BB%D0%B0%D1%82%D1%84%D0%BE%D1%80%D0%BC%D0%B0-Windows_%7C_Linux-0078D6?style=for-the-badge&logo=windows&logoColor=white" alt="Платформа" />
  <img src="https://img.shields.io/badge/%D0%A1%D1%82%D0%B5%D0%BA-Rust_%7C_Tauri_2_%7C_Svelte_5-DEA584?style=for-the-badge&logo=rust&logoColor=111216" alt="Стек" />
  <a href="https://discord.gg/PhByFpv6pc"><img src="https://img.shields.io/badge/Discord-%D0%A1%D0%BF%D1%96%D0%BB%D1%8C%D0%BD%D0%BE%D1%82%D0%B0-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord" /></a>
</p>

**[Завантажити](#download)** • **[Скріншоти](#showcase)** • **[Можливості](#features)** • **[Швидкий старт](#quick-start)** • **[Збірка](#build)** • **[Архітектура](#architecture)** • **[Спільнота](#community)**

</div>

---

<a id="download"></a>
## ⬇️ Завантаження

<div align="center">

<a href="https://github.com/MultiVisual/dota-visuasist/releases/latest">
  <img src="https://img.shields.io/badge/%D0%97%D0%B0%D0%B2%D0%B0%D0%BD%D1%82%D0%B0%D0%B6%D0%B8%D1%82%D0%B8_%D0%BE%D1%81%D1%82%D0%B0%D0%BD%D0%BD%D1%96%D0%B9_%D1%80%D0%B5%D0%BB%D1%96%D0%B7-DotaVisuAsist.exe_(v1.0.1)-FF387C?style=for-the-badge&logo=github&logoColor=white" alt="Завантажити останній реліз" />
</a>

</div>

<br />

| Файл | Платформа | Розмір | Вимоги |
| :--- | :--- | :--- | :--- |
| **`DotaVisuAsist.exe`** + `SHA256SUMS.txt` | Windows 10 / 11 (x64) | ~19.1 MB | WebView2 (вбудовано у Windows 11 та оновлену Windows 10) |
| Збірка з коду | Linux | — | Залежності наведено у розділі [Збірка з вихідного коду](#build) |

> [!WARNING]
> **Рання Альфа — є баги.** Dota VisuAsist зараз на стадії **Alpha** і може працювати нестабільно в реальних матчах. Про баги пишіть у [GitHub Issues](https://github.com/MultiVisual/dota-visuasist/issues/new) або в [Discord](https://discord.gg/PhByFpv6pc).

> [!NOTE]
> **Жодного читання пам’яті, інжекцій чи натискання клавіш за вас.** Dota VisuAsist використовує лише офіційний **Game State Integration** (`127.0.0.1:3000`) та захоплення екрану для драфту. Єдиний файл у папці гри — конфіг GSI, і лише після натискання **Connect Dota 2**.

> [!IMPORTANT]
> Програма не має цифрового підпису, тому SmartScreen може попередити при першому запуску. Перевірити хеш можна за допомогою `SHA256SUMS.txt` або зібрати файл самостійно.

---

<a id="showcase"></a>
## 🖼️ Демонстрація

<div align="center">
  <img src="docs/overlay.png" alt="Оверлей під час матчу" width="820" />
  <p><em>Рухомий прозорий оверлей під час матчу: таймери карти, предмети та живі показники відносно рангу</em></p>
  <img src="docs/main.png" alt="Головне вікно програми" width="820" />
  <p><em>Головне вікно: тир-листи, білди героїв, нотатки патчів та налаштування</em></p>
  <img src="docs/draft.png" alt="Віджет драфту" width="520" />
  <p><em>Компактний віджет драфту з контрпіками, синергіями та автоскануванням екрану</em></p>
</div>

---

<a id="features"></a>
## ✨ Ключові можливості

- **🧠 Розумний помічник драфту (All Pick & Captain's Mode)** — Рекомендації героїв під вашу позицію, ранг і пул. Аналізує контри, синергії, незабанені загрози, прогалини команди та зчитує піки прямо з екрану.
- **🧩 Клік-крізь оверлей у матчі** — Наступний предмет і час до його покупки, контр- і сейв-айтеми, порядок скілів і талантів, сапорт-панель (варди, сентрі, даст, смоки, байбек, TP), порівняння GPM/XPM/добивань/боїв/смертей із рангом та розбір смерті.
- **⏱️ Таймери карти й ненав’язливі нагадування** — Стаки, пули, руни, святині, лотос, Терзатель, облогові хвилі та нейтральні тіри (`src-tauri/data/timings.json`, патч 7.42a). Сповіщення не забирають фокус і вимикаються окремо.
- **📊 Білди, тир-листи та патчноути** — Дані OpenDota API із локальним кешем SQLite та стрічка патчів Valve для будь-якого героя.
- **🎨 5 стилів віджетів та зимова тема** — **Winter**, **Sunset**, **Glass**, **Cyber**, **Gold**. Зимовий режим додає сніг, гірлянду, шапки Санти на портрети та салют на вбивство.
- **🌍 Мультимовний UI та конфіги** — Інтерфейс **українською**, **англійською** та **російською**. Іменовані конфіги для обміну з друзями та власні правила в `rules.json`.

---

<a id="quick-start"></a>
## 🚀 Швидкий старт та керування

1. Завантажте **`DotaVisuAsist.exe`** зі сторінки [Releases](https://github.com/MultiVisual/dota-visuasist/releases/latest) і запустіть.
2. Програма відкривається маленьким вікном із кнопками Discord та GitHub. Натисніть **Подключить Dota 2**, щоб створити конфіг Game State Integration, потім **Открыть программу**.
3. Мова за замовчуванням російська: змініть її в останній вкладці (**Настройки** → **Язык интерфейса**). Під час першого підключення один раз відкриються наш профіль GitHub і сервер Discord.
4. У Steam додайте **`-gamestateintegration`** у параметри запуску Dota 2 та перезапустіть гру.
5. У налаштуваннях відео Dota 2 оберіть **«Вікно без рамки»** (ексклюзивний повноекранний режим перекриває оверлей).

| Гарячі клавіші | Дія |
| :--- | :--- |
| **`Ctrl + F9`** | Показати або сховати оверлей (`F9` залишається для паузи Dota) |
| **`Ctrl + F10`** | Режим розміщення: перетягування, зміна розміру, приховування та стиль віджетів |
| **`Ctrl + F8`** | Перемикання між авто, драфтом та матчем |

<details>
<summary><b>📁 Конфіги, власні правила <code>rules.json</code> та вирішення проблем</b></summary>

Усі файли зберігаються у `%AppData%\MultiVisuals\DotaVisuAsist`:

| Файл | Призначення |
| :--- | :--- |
| `settings.json` | Поточні налаштування та позиції віджетів |
| `configs\*.json` | Іменовані конфіги для збереження, завантаження та обміну |
| `rules.json` | Власні теги героїв, контри, синергії та пари |
| `profile.json` | Ваші пули героїв |

**Приклад `rules.json`:**
```json
{
  "heroes": { "axe": { "add_tags": ["save"], "remove_tags": [], "positions": { "3": 0.9, "4": 0.1 } } },
  "counters": [{ "enemy": "illusions", "pick": "aoe", "weight": 3 }],
  "synergies": [{ "ally": "late", "pick": "save", "weight": 2 }],
  "pairs": [{ "hero": "axe", "vs": "phantom_lancer", "weight": 2, "note": "Counter Helix on illusions" }],
  "items": []
}
```

**Вирішення проблем:**
- **Гра не підключена:** Перевірте параметр `-gamestateintegration` і повторно натисніть **Connect Dota 2** після оновлення.
- **Оверлей не видно поверх гри:** Перемкніть Dota 2 на **вікно без рамки**.
- **Не розпізнаються піки:** Запустіть перевірку на скріншоті (результат запишеться поруч у `.txt`):
  ```powershell
  .\DotaVisuAsist.exe --test-image .\screenshot.png
  ```

</details>

<details>
<summary><b>⚠️ Відомі обмеження</b></summary>

- Dota 2 GSI не передає, хто саме завдав летальної шкоди, тому розбір смерті показує лише швидкість та отримані дизейбли.
- Ворожі піки відсутні у GSI гравця — вони зчитуються зі скріншоту (найкраще 16:9 на головному моніторі) або вводяться вручну.
- Еталони статистики беруться з усього матчу OpenDota (із перекосом у розібрані / про-ігри).
- Таймінги й правила предметів розраховані на патч **7.42a**.
- Версія 1.0 перевірялася на симульованих даних — про помилки у реальних матчах пишіть в Issues.

</details>

---

<a id="build"></a>
## 🛠️ Збірка з вихідного коду

Потрібні **Rust (stable)**, **Node.js 22.12+** та на Windows — **Visual Studio C++ Build Tools**.

```powershell
# Встановлення залежностей фронтенду
npm install

# Запуск у режимі розробки
npm run tauri dev

# Збірка окремого релізного exe
npm run tauri build -- --no-bundle

# Тести й перевірки
npm test
npm run check
cargo test --manifest-path src-tauri/Cargo.toml
```

<details>
<summary><b>🐧 Залежності для Linux та оновлення матчапів</b></summary>

Системні пакети для Linux:
```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev libpipewire-0.3-dev \
  libxcb1-dev libxrandr-dev libdbus-1-dev libclang-dev
```

Оновити вбудовану таблицю матчапів OpenDota (`src-tauri/data/public.json`):
```powershell
python -I tools/update_matchups.py
```

</details>

---

<a id="architecture"></a>
## 🧠 Архітектура

Побудовано на **Tauri 2** (Rust) + **Svelte 5** / **TypeScript 5.9** / **Vite 8**. Деталі у [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

<details>
<summary><b>📂 Основні модулі</b></summary>

| Шлях | Призначення |
| :--- | :--- |
| `src-tauri/src/core/` | Чиста тестована логіка: скоринг, правила предметів, білди, нагадування, зір |
| `src-tauri/src/data/` | Клієнт OpenDota, кеш SQLite, таблиця матчапів, патчноути, конфіги й правила |
| `src-tauri/src/gsi.rs` | Локальний сервер `127.0.0.1:3000` для прийому Game State Integration |
| `src-tauri/src/overlay.rs`, `notify.rs` | Прозорий клік-крізь оверлей, глобальні хоткеї, тости без фокусу |
| `src-tauri/src/screen.rs` | Захоплення екрану через `xcap` |
| `src-tauri/data/` | Статичні дані: `heroes.json`, `relations.json`, `items.json`, `timings.json`, `public.json` |
| `src/ui/`, `src/lib/` | Віджети Svelte 5, збереження розкладки, порядок Captain's Mode, позиції шапок |

</details>

---

<a id="community"></a>
## 🌐 Корисні посилання

<div align="center">

[![Discord](https://img.shields.io/badge/Discord-Multi_Visual-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/PhByFpv6pc)
[![Профіль MultiVisual](https://img.shields.io/badge/MultiVisual-%D0%9F%D1%80%D0%BE%D1%84%D1%96%D0%BB%D1%8C_GitHub-181717?style=for-the-badge&logo=github)](https://github.com/MultiVisual)
[![Архітектура](https://img.shields.io/badge/Docs-%D0%90%D1%80%D1%85%D1%96%D1%82%D0%B5%D0%BA%D1%82%D1%83%D1%80%D0%B0-3B82F6?style=for-the-badge&logo=readthedocs&logoColor=white)](docs/ARCHITECTURE.md)
[![Changelog](https://img.shields.io/badge/Changelog-%D0%86%D1%81%D1%82%D0%BE%D1%80%D1%96%D1%8F_%D0%B7%D0%BC%D1%96%D0%BD-FFB03A?style=for-the-badge&logo=readthedocs&logoColor=111216)](CHANGELOG.md)
[![Повідомити про баг](https://img.shields.io/badge/Issues-%D0%9F%D0%BE%D0%B2%D1%96%D0%B4%D0%BE%D0%BC%D0%B8%D1%82%D0%B8_%D0%BF%D1%80%D0%BE_%D0%B1%D0%B0%D0%B3-E60039?style=for-the-badge&logo=github)](https://github.com/MultiVisual/dota-visuasist/issues/new)
[![Third-Party](https://img.shields.io/badge/Credits-Third--Party-1E1F26?style=for-the-badge)](THIRD-PARTY.md)

</div>

---

<div align="center">
  <sub>Не пов’язано і не схвалено Valve Corporation. Dota 2 та арт героїв/предметів належать Valve. Статистика — <a href="https://www.opendota.com/">OpenDota</a>. Шрифти та ліцензії — у <a href="THIRD-PARTY.md">THIRD-PARTY.md</a>.</sub>
</div>

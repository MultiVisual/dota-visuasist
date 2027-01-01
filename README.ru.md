<div align="center">

<img src="src-tauri/icons/128x128@2x.png" alt="Логотип Dota VisuAsist" width="128" />

# Dota VisuAsist

**Компаньон для Dota 2 без инъекций: умные подсказки на драфте, распознавание пиков с экрана, прозрачный оверлей поверх игры, таймеры карты и зимнее оформление.**

[![English](https://img.shields.io/badge/lang-English-1E1F26?style=flat-square)](README.md)
[![Українська](https://img.shields.io/badge/lang-%D0%A3%D0%BA%D1%80%D0%B0%D1%97%D0%BD%D1%81%D1%8C%D0%BA%D0%B0-1E1F26?style=flat-square)](README.uk.md)
[![Русский](https://img.shields.io/badge/lang-%D0%A0%D1%83%D1%81%D1%81%D0%BA%D0%B8%D0%B9-FF387C?style=flat-square)](README.ru.md)

<p>
  <a href="https://github.com/MultiVisual/dota-visuasist/releases/latest"><img src="https://img.shields.io/github/v/release/MultiVisual/dota-visuasist?style=for-the-badge&color=FF387C&label=%D0%A0%D0%95%D0%9B%D0%98%D0%97" alt="Последний релиз" /></a>
  <img src="https://img.shields.io/badge/%D0%A1%D1%82%D0%B0%D1%82%D1%83%D1%81-%D0%90%D0%BB%D1%8C%D1%84%D0%B0_(%D0%B5%D1%81%D1%82%D1%8C_%D0%B1%D0%B0%D0%B3%D0%B8)-F59E0B?style=for-the-badge" alt="Статус Альфа" />
  <a href="https://github.com/MultiVisual/dota-visuasist/releases"><img src="https://img.shields.io/github/downloads/MultiVisual/dota-visuasist/total?style=for-the-badge&color=FFB03A&label=%D0%A1%D0%9A%D0%90%D0%A7%D0%98%D0%92%D0%90%D0%9D%D0%98%D0%99" alt="Скачивания" /></a>
  <img src="https://img.shields.io/badge/%D0%9B%D0%B8%D1%86%D0%B5%D0%BD%D0%B7%D0%B8%D1%8F-All_Rights_Reserved-1E1F26?style=for-the-badge" alt="Лицензия" />
  <img src="https://img.shields.io/badge/%D0%9F%D0%BB%D0%B0%D1%82%D1%84%D0%BE%D1%80%D0%BC%D0%B0-Windows_%7C_Linux-0078D6?style=for-the-badge&logo=windows&logoColor=white" alt="Платформа" />
  <img src="https://img.shields.io/badge/%D0%A1%D1%82%D0%B5%D0%BA-Rust_%7C_Tauri_2_%7C_Svelte_5-DEA584?style=for-the-badge&logo=rust&logoColor=111216" alt="Стек" />
  <a href="https://discord.gg/PhByFpv6pc"><img src="https://img.shields.io/badge/Discord-%D0%A1%D0%BE%D0%BE%D0%B1%D1%89%D0%B5%D1%81%D1%82%D0%B2%D0%BE-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord" /></a>
</p>

**[Скачать](#download)** • **[Скриншоты](#showcase)** • **[Возможности](#features)** • **[Быстрый старт](#quick-start)** • **[Сборка](#build)** • **[Архитектура](#architecture)** • **[Сообщество](#community)**

</div>

---

<a id="download"></a>
## ⬇️ Скачать

<div align="center">

<a href="https://github.com/MultiVisual/dota-visuasist/releases/latest">
  <img src="https://img.shields.io/badge/%D0%A1%D0%BA%D0%B0%D1%87%D0%B0%D1%82%D1%8C_%D0%BF%D0%BE%D1%81%D0%BB%D0%B5%D0%B4%D0%BD%D0%B8%D0%B9_%D1%80%D0%B5%D0%BB%D0%B8%D0%B7-DotaVisuAsist.exe_(v1.0.1)-FF387C?style=for-the-badge&logo=github&logoColor=white" alt="Скачать последний релиз" />
</a>

</div>

<br />

| Файл | Платформа | Размер | Требования |
| :--- | :--- | :--- | :--- |
| **`DotaVisuAsist.exe`** + `SHA256SUMS.txt` | Windows 10 / 11 (x64) | ~19.1 MB | WebView2 (встроен в Windows 11 и обновлённую Windows 10) |
| Сборка из исходников | Linux | — | Зависимости указаны в разделе [Сборка из исходников](#build) |

> [!WARNING]
> **Ранняя Альфа — есть баги.** Dota VisuAsist сейчас на стадии **Alpha** и может работать нестабильно в реальных матчах. О багах пишите в [GitHub Issues](https://github.com/MultiVisual/dota-visuasist/issues/new) или в [Discord](https://discord.gg/PhByFpv6pc).

> [!NOTE]
> **Никакого чтения памяти, инъекций или нажатий кнопок за вас.** Dota VisuAsist использует только официальный **Game State Integration** (`127.0.0.1:3000`) и захват экрана для драфта. Единственный файл в папке игры — конфиг GSI, и только после нажатия **Connect Dota 2**.

> [!IMPORTANT]
> Программа не подписана сертификатом, поэтому SmartScreen может предупредить при первом запуске. Сверить контрольную сумму можно по `SHA256SUMS.txt` или собрать exe самостоятельно.

---

<a id="showcase"></a>
## 🖼️ Демонстрация

<div align="center">
  <img src="docs/overlay.png" alt="Оверлей во время матча" width="820" />
  <p><em>Прозрачный оверлей с кликами сквозь виджеты: таймеры карты, предметы и показатели относительно ранга</em></p>
  <img src="docs/main.png" alt="Главное окно программы" width="820" />
  <p><em>Главное окно: тир-листы, билды героев, заметки патчей и настройки</em></p>
  <img src="docs/draft.png" alt="Виджет драфта" width="520" />
  <p><em>Компактный виджет драфта с контрпиками, синергиями и автосканированием экрана</em></p>
</div>

---

<a id="features"></a>
## ✨ Ключевые возможности

- **🧠 Умный помощник драфта (All Pick & Captain's Mode)** — Рекомендации героев под вашу позицию, ранг и пул. Учитывает контрпики, синергии, незабаненные угрозы, слабые места команды и считывает пики с экрана.
- **🧩 Прозрачный оверлей в матче** — Следующий предмет и время до покупки, контр- и сейв-предметы, порядок скиллов и талантов, панель саппорта (варды, сентри, даст, смоки, байбек, TP), сравнение GPM/XPM/добиваний/драк/смертей с рангом и разбор смерти.
- **⏱️ Таймеры карты и напоминания** — Стаки, пулы, руны, святыни, лотос, Терзатель, осадные волны и нейтральные тиры (`src-tauri/data/timings.json`, патч 7.42a). Уведомления не забирают фокус и отключаются по отдельности.
- **📊 Билды, тир-листы и патчноуты** — Данные OpenDota API с локальным кешем SQLite и лента патчей Valve для любого героя.
- **🎨 5 стилей виджетов и зимняя тема** — **Winter**, **Sunset**, **Glass**, **Cyber**, **Gold**. Зимний режим добавляет снег, гирлянду, шапки Санты на портреты и салют на убийство.
- **🌍 Мультиязычный UI и конфиги** — Интерфейс на **русском**, **украинском** и **английском**. Именованные конфиги для обмена с друзьями и пользовательские правила в `rules.json`.

---

<a id="quick-start"></a>
## 🚀 Быстрый старт и управление

1. Скачайте **`DotaVisuAsist.exe`** со страницы [Releases](https://github.com/MultiVisual/dota-visuasist/releases/latest) и запустите.
2. Приложение открывается маленьким окном с кнопками Discord и GitHub. Нажмите **Подключить Dota 2**, чтобы создать конфиг Game State Integration, затем **Открыть программу**.
3. Язык по умолчанию русский, сменить его можно в **Настройках** → **Язык интерфейса**. При первом подключении один раз откроются наш профиль GitHub и сервер Discord.
4. В Steam добавьте **`-gamestateintegration`** в параметры запуска Dota 2 и перезапустите игру.
5. В настройках видео Dota 2 выберите **«Окно без рамки»** (эксклюзивный полный экран перекрывает оверлей).

| Горячие клавиши | Действие |
| :--- | :--- |
| **`Ctrl + F9`** | Показать или скрыть оверлей (`F9` оставлен для паузы Dota) |
| **`Ctrl + F10`** | Режим раскладки: перетаскивание, размер, скрытие и стиль виджетов |
| **`Ctrl + F8`** | Переключение между авто, драфтом и матчем |

<details>
<summary><b>📁 Конфиги, свои правила <code>rules.json</code> и решение проблем</b></summary>

Все файлы хранятся в `%AppData%\MultiVisuals\DotaVisuAsist`:

| Файл | Назначение |
| :--- | :--- |
| `settings.json` | Текущие настройки и позиции виджетов |
| `configs\*.json` | Именованные конфиги для сохранения, загрузки и обмена |
| `rules.json` | Свои теги героев, контры, синергии и пары |
| `profile.json` | Ваши пулы героев |

**Пример `rules.json`:**
```json
{
  "heroes": { "axe": { "add_tags": ["save"], "remove_tags": [], "positions": { "3": 0.9, "4": 0.1 } } },
  "counters": [{ "enemy": "illusions", "pick": "aoe", "weight": 3 }],
  "synergies": [{ "ally": "late", "pick": "save", "weight": 2 }],
  "pairs": [{ "hero": "axe", "vs": "phantom_lancer", "weight": 2, "note": "Counter Helix on illusions" }],
  "items": []
}
```

**Решение проблем:**
- **Игра не подключена:** Проверьте `-gamestateintegration` и нажмите **Connect Dota 2** повторно после обновления.
- **Оверлей не виден поверх игры:** Переключите Dota 2 на **окно без рамки**.
- **Не распознаются пики:** Проверьте скриншот вручную (результат сохранится рядом в `.txt`):
  ```powershell
  .\DotaVisuAsist.exe --test-image .\screenshot.png
  ```

</details>

<details>
<summary><b>⚠️ Известные ограничения</b></summary>

- Dota 2 GSI не сообщает, кто именно нанёс смертельный урон, поэтому разбор смерти показывает только скорость и полученные дизейблы.
- Вражеские пики отсутствуют в GSI игрока — они считываются с экрана (лучше всего 16:9 на основном мониторе) или вводятся вручную.
- Ориентиры статистики берутся по целому матчу OpenDota (с уклоном в разобранные и про-игры).
- Тайминги и правила предметов рассчитаны на патч **7.42a**.
- Версия 1.0 проверялась на симулированных данных — об ошибках в реальных матчах сообщайте в Issues.

</details>

---

<a id="build"></a>
## 🛠️ Сборка из исходников

Нужны **Rust (stable)**, **Node.js 22.12+** и на Windows — **Visual Studio C++ Build Tools**.

```powershell
# Установка зависимостей фронтенда
npm install

# Запуск в режиме разработки
npm run tauri dev

# Сборка отдельного релизного exe
npm run tauri build -- --no-bundle

# Тесты и проверки
npm test
npm run check
cargo test --manifest-path src-tauri/Cargo.toml
```

<details>
<summary><b>🐧 Зависимости для Linux и обновление матчапов</b></summary>

Системные пакеты для Linux:
```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev libpipewire-0.3-dev \
  libxcb1-dev libxrandr-dev libdbus-1-dev libclang-dev
```

Обновить встроенную таблицу матчапов OpenDota (`src-tauri/data/public.json`):
```powershell
python -I tools/update_matchups.py
```

</details>

---

<a id="architecture"></a>
## 🧠 Архитектура

Построено на **Tauri 2** (Rust) + **Svelte 5** / **TypeScript 5.9** / **Vite 8**. Подробности в [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

<details>
<summary><b>📂 Основные модули</b></summary>

| Путь | Назначение |
| :--- | :--- |
| `src-tauri/src/core/` | Чистая тестируемая логика: скоринг, правила предметов, билды, напоминания, зрение |
| `src-tauri/src/data/` | Клиент OpenDota, кеш SQLite, таблица матчапов, патчноуты, конфиги и правила |
| `src-tauri/src/gsi.rs` | Локальный сервер `127.0.0.1:3000` для приёма Game State Integration |
| `src-tauri/src/overlay.rs`, `notify.rs` | Прозрачный оверлей, глобальные хоткеи, тосты без фокуса |
| `src-tauri/src/screen.rs` | Захват экрана через `xcap` |
| `src-tauri/data/` | Статические данные: `heroes.json`, `relations.json`, `items.json`, `timings.json`, `public.json` |
| `src/ui/`, `src/lib/` | Виджеты Svelte 5, сохранение раскладки, порядок Captain's Mode, позиции шапок |

</details>

---

<a id="community"></a>
## 🌐 Полезные ссылки

<div align="center">

[![Discord](https://img.shields.io/badge/Discord-Multi_Visual-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/PhByFpv6pc)
[![Профиль MultiVisual](https://img.shields.io/badge/MultiVisual-%D0%9F%D1%80%D0%BE%D1%84%D0%B8%D0%BB%D1%8C_GitHub-181717?style=for-the-badge&logo=github)](https://github.com/MultiVisual)
[![Архитектура](https://img.shields.io/badge/Docs-%D0%90%D1%80%D1%85%D0%B8%D1%82%D0%B5%D0%BA%D1%82%D1%83%D1%80%D0%B0-3B82F6?style=for-the-badge&logo=readthedocs&logoColor=white)](docs/ARCHITECTURE.md)
[![Changelog](https://img.shields.io/badge/Changelog-%D0%98%D1%81%D1%82%D0%BE%D1%80%D0%B8%D1%8F_%D0%B8%D0%B7%D0%BC%D0%B5%D0%BD%D0%B5%D0%BD%D0%B8%D0%B9-FFB03A?style=for-the-badge&logo=readthedocs&logoColor=111216)](CHANGELOG.md)
[![Сообщить о баге](https://img.shields.io/badge/Issues-%D0%A1%D0%BE%D0%BE%D0%B1%D1%89%D0%B8%D1%82%D1%8C_%D0%BE_%D0%B1%D0%B0%D0%B3%D0%B5-E60039?style=for-the-badge&logo=github)](https://github.com/MultiVisual/dota-visuasist/issues/new)
[![Third-Party](https://img.shields.io/badge/Credits-Third--Party-1E1F26?style=for-the-badge)](THIRD-PARTY.md)

</div>

---

<div align="center">
  <sub>Не связано и не одобрено Valve Corporation. Dota 2 и арт героев/предметов принадлежат Valve. Статистика — <a href="https://www.opendota.com/">OpenDota</a>. Шрифты и лицензии — в <a href="THIRD-PARTY.md">THIRD-PARTY.md</a>.</sub>
</div>

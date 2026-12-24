<div align="center">
  <img src="assets/banner.svg" alt="Ruston Pulse - спокойный фокус-таймер, который дышит вместе с вами" width="100%" />
</div>

<p align="center">
  <a href="README.md">English</a> · <strong>Русский</strong>
</p>

<p align="center">
  <img src="https://readme-typing-svg.demolab.com?font=Inter&weight=600&size=19&pause=1400&color=FFA476&center=true&vCenter=true&width=760&lines=%D0%A1%D0%BF%D0%BE%D0%BA%D0%BE%D0%B9%D0%BD%D1%8B%D0%B9+%D1%84%D0%BE%D0%BA%D1%83%D1%81-%D1%82%D0%B0%D0%B9%D0%BC%D0%B5%D1%80%2C+%D0%BA%D0%BE%D1%82%D0%BE%D1%80%D1%8B%D0%B9+%D0%B4%D1%8B%D1%88%D0%B8%D1%82+%D0%B2%D0%BC%D0%B5%D1%81%D1%82%D0%B5+%D1%81+%D0%B2%D0%B0%D0%BC%D0%B8.;%D0%A2%D1%8F%D0%BD%D0%B8+%D0%BA%D0%BE%D0%BB%D1%8C%D1%86%D0%BE.+%D0%9A%D1%80%D1%83%D1%82%D0%B8+%D0%BA%D0%BE%D0%BB%D1%91%D1%81%D0%B8%D0%BA%D0%BE.+%D0%96%D0%BC%D0%B8+Space.;Rust%2C+egui%2C+%D0%BE%D0%B4%D0%B8%D0%BD+%D0%BC%D0%B0%D0%BB%D0%B5%D0%BD%D1%8C%D0%BA%D0%B8%D0%B9+%D0%BD%D0%B0%D1%82%D0%B8%D0%B2%D0%BD%D1%8B%D0%B9+%D0%B1%D0%B8%D0%BD%D0%B0%D1%80%D0%BD%D0%B8%D0%BA.;%D0%A4%D0%BE%D0%BA%D1%83%D1%81%2C+%D0%BA%D0%BE%D1%82%D0%BE%D1%80%D1%8B%D0%B9+%D0%B2%D0%B8%D0%B4%D0%BD%D0%BE." alt="Typing SVG" />
</p>

<p align="center">
  <a href="https://github.com/synt2x/ruston-pulse/releases/latest"><img src="https://img.shields.io/badge/release-v0.1.0-252335?style=for-the-badge&logo=github&logoColor=FFA476" alt="Latest release" /></a>
  <img src="https://img.shields.io/badge/platform-Windows_%7C_macOS_%7C_Linux-252335?style=for-the-badge&logo=rust&logoColor=72D9FF" alt="Windows | macOS | Linux" />
  <img src="https://img.shields.io/badge/Rust-1.85+-252335?style=for-the-badge&logo=rust&logoColor=FFA476" alt="Rust 1.85+" />
  <img src="https://img.shields.io/badge/GUI-eframe_%2F_egui-252335?style=for-the-badge&logoColor=FFD27D" alt="eframe / egui" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-252335?style=for-the-badge&logo=opensourceinitiative&logoColor=D7A1FF" alt="MIT License" /></a>
</p>

## { О проекте }

**Ruston Pulse** — спокойный фокус-таймер для рабочего стола от [Mentetiq](https://github.com/Mentetiq) / [synt2x](https://github.com/synt2x): одно окно, одно дышащее кольцо, ноль шума. Это маленькое нативное приложение на Rust, собранное на [eframe/egui](https://github.com/emilk/egui) — без Electron, без браузера, просто один исполняемый файл.

- **Одно кольцо, одна задача** - выставил время, запустил фокус и смотришь, как кольцо спокойно дышит, пока идёт таймер. Интерфейс тихий, чтобы внимание оставалось вашим.
- **Прямые жесты** - потяни за ручку на кольце, чтобы задать минуты (1–90), покрути колёсико для точной подстройки, нажми Space или кнопку для старта/паузы. Время реагирует сразу, прямо под рукой.
- **Ничего не блокирует** - пауза, продолжение, сброс или смена длительности в любой момент. Не нужно ждать, пока «доиграет» анимация.
- **Живое, но спокойное** - мягкое дыхание подсветки, плавный прогресс, аккуратные переходы состояний и деликатный пульс на финише. Движение здесь объясняет состояние, а не украшает экран.
- **В стиле RustonOS** - тёмная стеклянная поверхность, коралловый акцент, бирюзовая ручка, лиловое состояние паузы. Знакомая палитра семейства RustonOS в нативном десктопном приложении.

## { Превью }

<p align="center">
  <img src="assets/screenshot.svg" alt="Ruston Pulse - фокус-таймер с дышащим кольцом" width="100%" />
</p>

## { Возможности }

| Область | Что делает |
| :--- | :--- |
| **Фокус-таймер** | От 1 до 90 минут, старт/пауза/продолжение/сброс. Оставшееся время читается с одного взгляда. |
| **Дышащее кольцо** | Анимированное кольцо прогресса с мягким свечением, которое «дышит» в покое и во время фокуса. На финише — спокойный пульс. |
| **Настройка жестом** | Возьми бирюзовую ручку на кольце и потяни по кругу — длительность следует за указателем 1:1. |
| **Точная подстройка** | Наведи на кольцо и покрути колёсико, чтобы менять время на минуту. |
| **Пресеты** | Быстрый выбор на 5 / 15 / 25 / 45 минут. |
| **Клавиатура** | `Space` старт/пауза, `R` сброс, `↑/↓` изменить минуты (когда таймер не запущен). |
| **Нативно и компактно** | Чистый Rust, один исполняемый файл, release-сборка со `strip` и LTO. Работает на Windows, macOS и Linux. |

## { Установка }

### Скачать готовую сборку

Заберите свежий бинарник под свою платформу в **[Releases](https://github.com/synt2x/ruston-pulse/releases/latest)**:

| Платформа | Файл | Примечание |
| :--- | :--- | :--- |
| **Windows** | `ruston-pulse-windows-x86_64.exe` | Скачайте и запустите. При первом запуске Windows SmartScreen может попросить подтверждение. |
| **macOS** | `ruston-pulse-macos-x86_64` / `ruston-pulse-macos-aarch64` | Сделайте файл исполняемым: `chmod +x ./ruston-pulse-macos-*`, затем запустите. |
| **Linux** | `ruston-pulse-linux-x86_64` | Сделайте файл исполняемым: `chmod +x ./ruston-pulse-linux-x86_64`, затем запустите. |

### Сборка из исходников

Нужен **Rust 1.85+** (edition 2024). Установить можно через [rustup](https://rustup.rs/).

```bash
git clone https://github.com/synt2x/ruston-pulse.git
cd ruston-pulse
cargo run --release
```

Готовый бинарник появится здесь:

- Windows: `target/release/ruston-pulse.exe`
- macOS / Linux: `target/release/ruston-pulse`

#### Системные пакеты для Linux

На Linux для eframe/egui (glow + winit) нужны системные библиотеки. Установите их перед сборкой:

**Debian / Ubuntu**
```bash
sudo apt-get update
sudo apt-get install -y libclang-dev libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev
```

**Fedora**
```bash
sudo dnf install clang clang-devel clang-tools-extra libxkbcommon-devel pkg-config openssl-devel libxcb-devel gtk3-devel
```

**Arch**
```bash
sudo pacman -S clang gtk3 libxcb libxkbcommon
```

### Запуск

```bash
# из исходников
cargo run --release

# или напрямую готовый бинарник
./target/release/ruston-pulse        # macOS / Linux
.\target\release\ruston-pulse.exe    # Windows
```

## { Управление }

| Действие | Как |
| :--- | :--- |
| Старт / пауза / продолжить | `Space` или кнопка **Start / Pause / Resume** |
| Сброс | `R` или кнопка **Reset** |
| Задать время жестом | Потянуть бирюзовую ручку по кольцу |
| Подстроить время | Колёсико мыши над кольцом или `↑` / `↓` |
| Быстрые пресеты | Кнопки `5m` / `15m` / `25m` / `45m` |
| Вкл/выкл дыхание подсветки | Клик по подсказке внизу окна |

## { Сборка и проверки }

```bash
# форматирование
cargo fmt

# линтер (предупреждения = ошибки)
cargo clippy --all-targets --all-features -- -D warnings

# тесты
cargo test

# release-сборка (маленькая, stripped, LTO)
cargo build --release
```

## { Стек }

<p align="center">
  <img src="https://img.shields.io/badge/Rust-252335?style=for-the-badge&logo=rust&logoColor=FFA476" alt="Rust" />
  <img src="https://img.shields.io/badge/eframe-252335?style=for-the-badge&logoColor=72D9FF" alt="eframe" />
  <img src="https://img.shields.io/badge/egui-252335?style=for-the-badge&logoColor=FFD27D" alt="egui" />
  <img src="https://img.shields.io/badge/glow-252335?style=for-the-badge&logoColor=D7A1FF" alt="glow" />
</p>

<details>
<summary><b>Структура репозитория</b></summary>

```
src/
  main.rs     точка входа, настройка окна
  app.rs      состояние таймера, жесты, отрисовка и анимация
  theme.rs    палитра RustonOS
assets/       баннер и превью
.github/
  workflows/  CI и релизные сборки под все платформы
Cargo.toml    пакет + release-профиль (LTO, strip, opt-level=z)
```

</details>

Логика намеренно простая и локальная: понятная машина состояний (`Idle → Running → Paused → Done`), монотонный тик и кольцо, нарисованное painter-ом. Без сети, без async-рантайма, без тяжёлых зависимостей.

## { Дизайн-заметки }

- **Отклик сразу.** Перетаскивание ручки меняет длительность 1:1 за указателем; колёсико и клавиатура работают без задержки.
- **Прерываемость.** Пауза, сброс и смена пресета доступны в любой момент — никаких блокирующих переходов.
- **Движение по делу.** Мягкое «дыхание» — спокойная обратная связь, дуга прогресса и финишный пульс показывают состояние. Его можно выключить кликом по подсказке внизу.
- **Палитра RustonOS.** Глубокие поверхности `#1A1A29` / `#252335`, коралловый акцент `#FFA476`, бирюзовое взаимодействие `#72D9FF`, лиловая пауза `#D7A1FF` — в одной семье с другими проектами RustonOS.

## { Ограничения }

- **Без сети, телеметрии и секретов.** Приложение полностью локальное и никуда не ходит по сети.
- **Таймер работает в приложении.** Фокус-таймер идёт, пока открыто окно. Системного фонового демона и уведомлений ОС пока нет.
- **Одно окно, одна задача.** Ruston Pulse намеренно маленький — спокойный таймер, а не менеджер задач.

## { Ссылки }

- **Автор** - [Yaroslav (synt2x)](https://github.com/synt2x)
- **Организация** - [@Mentetiq](https://github.com/Mentetiq)
- **Релизы** - [synt2x/ruston-pulse/releases](https://github.com/synt2x/ruston-pulse/releases)
- **English version** - [README.md](README.md)
- **Лицензия** - [MIT](LICENSE)

---

<p align="center">
  <sub>{ Ruston Pulse — спокойный фокус-таймер семьи RustonOS — маленькие инструменты, видимый результат. }</sub>
</p>

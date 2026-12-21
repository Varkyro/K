uk<p align="center">
  <a href="https://getartcraft.com/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/brand/artcraft-logo-white.svg">
      <img alt="ArtCraft" src="docs/brand/artcraft-logo.svg" width="200">
    </picture>
  </a>
</p>

<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/ai.storyteller.craft-anything.png" width="128" height="128" alt="Іконка Craft Anything: гравірований крук на синій плитці">
</p>

<h1 align="center">Craft Anything</h1>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ja.md">日本語</a> · <a href="README.zh.md">简体中文</a> · <a href="README.zh-hant.md">繁體中文</a> · <a href="README.ko.md">한국어</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.pt.md">Português</a> · <a href="README.th.md">ไทย</a> · <a href="README.tr.md">Türkçe</a> · <b>Українська</b>
</p>

<p align="center">
  <b>Дізнайтеся, як працює будь-який вебсайт, застосунок чи гра, а потім попросіть ШІ створити власну версію; відкритий рушій на чистому Rust, що працює за принципом «чистої кімнати».</b><br>
  Вкажіть ціль, скажіть, чого ви хочете, і він вивчить оригінал за допомогою справжніх інструментів інспекції,<br>
  доручить кодувальному агенту створити новий проєкт, звірить результат з оригіналом і доопрацює його.
</p>

<p align="center">
  <img alt="100% Rust" src="https://img.shields.io/badge/100%25-Rust-b7410e?style=flat-square&logo=rust">
  <img alt="macOS · Windows · Linux · FreeBSD · Web" src="https://img.shields.io/badge/macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20FreeBSD%20%C2%B7%20Web-native-2d81ff?style=flat-square">
  <img alt="Ліцензія: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-3a3a3a?style=flat-square">
  <img alt="Статус: рання альфа" src="https://img.shields.io/badge/status-early%20alpha-d69e2e?style=flat-square">
  <br>
  <a href="https://sonarcloud.io/project/overview?id=storytold_craft-anything"><img alt="Перевірено SonarCloud" src="https://img.shields.io/badge/Scanned_by-SonarCloud-4b9fd5?style=flat-square&logo=sonarqubecloud&logoColor=white"></a>
  <a href="https://coderabbit.ai"><img alt="Рев'ю від CodeRabbit" src="https://img.shields.io/coderabbit/prs/github/storytold/craft-anything?style=flat-square&label=Reviewed%20by%20CodeRabbit&logo=coderabbit"></a>
</p>

<p align="center">
  <a href="https://discord.gg/artcraft"><img alt="Приєднуйтесь до спільноти ArtCraft у Discord" src="https://img.shields.io/badge/Join%20us%20on%20Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" height="40"></a>
</p>

<p align="center">
  <a href="#завантаження"><b>Завантажити Craft Anything</b></a> ·
  <a href="https://getartcraft.com/">ArtCraft</a> ·
  <a href="https://getartcraft.com/apps">Усі застосунки Craft</a>
</p>

<br>

<p align="center">
  <img src="docs/images/project-website.png" alt="Проєкт вебсайту в Craft Anything: перевірка показує, що ще не збігається і наскільки схожа кожна сторінка, будівельник повідомляє, що його версія готова, картка підтвердження запитує дозвіл на запуск команди, а план показує два виконані кроки з чотирьох" width="100%">
  <br>
  <sub>Проєкт вебсайту: кожна перевірка показує, наскільки збірка схожа на оригінал, ви схвалюєте все, що виходить за межі правил, а план показує, що залишилося.</sub>
</p>

> [!NOTE]
> **ArtCraft — це спільнота митців з усіх сфер життя.** Художники, фотографи,
> режисери, ілюстратори, дизайнери, аніматори, аматори та люди, які взяли в руки олівець
> минулого тижня. Якщо ви щось створюєте, ви один із нас. **[Заходьте привітатися в Discord](https://discord.gg/artcraft).**

<p align="center">
  <a href="#як-це-працює">Як це працює</a> ·
  <a href="#два-способи-використання">Два способи використання</a> ·
  <a href="#ші">ШІ</a> ·
  <a href="#створено-для-агентів">Агенти</a> ·
  <a href="#під-капотом">Під капотом</a> ·
  <a href="#початок-роботи">Початок роботи</a> ·
  <a href="#статус">Статус</a> ·
  <a href="#завантаження">Завантаження</a> ·
  <a href="https://discord.gg/artcraft">Discord</a>
</p>

<br>

<table>
  <tr>
    <td width="25%" valign="top">
      <h3>🔍 Вивчайте будь-що</h3>
      Вебсайти, десктопні застосунки, мобільні застосунки, ігри та файли: справжні інструменти інспекції з'ясовують, як вони побудовані і що роблять, з доказами за кожною відповіддю.
    </td>
    <td width="25%" valign="top">
      <h3>🛠️ Створюйте своє</h3>
      Скажіть, чого ви хочете («Відтвори цей вебсайт», «Відтвори геймплей цієї гри на Rust»), і кодувальний агент створить новий проєкт на потрібному вам стеку.
    </td>
    <td width="25%" valign="top">
      <h3>✅ Перевірено, а не вгадано</h3>
      Кожна збірка порівнюється з оригіналом (сторінки за трьох ширин екрана, власний самотест гри, запуски застосунку) і доопрацьовується, доки не стане близькою до нього.
    </td>
    <td width="25%" valign="top">
      <h3>🤖 Готовий до агентів</h3>
      320 інструментів, кожен із яких є командою CLI та інструментом MCP, тож будь-який агент може керувати тим самим рушієм, що й застосунок. Для інспекції ШІ не потрібен.
    </td>
  </tr>
</table>

<br>

## Як це працює

Вкажіть Craft Anything ціль, скажіть, чого ви хочете, і натисніть «Старт». Робота йде у чотири кроки,
і щоразу, коли рішення за вами, він запитує простими словами:

1. **Вивчення:** інспекція оригіналу: його сторінок за всіх ширин, коду, файлів, того, як він працює.
2. **Побудова:** кодувальний агент створює новий проєкт мовою, фреймворком або рушієм,
   які названі у вашому запиті (або розумними типовими).
3. **Перевірка:** порівняння збірки з оригіналом і перелік того, що ще не збігається.
4. **Готово:** відкрийте, зіграйте або перегляньте результат чи попросіть зміни, і він його доопрацює.

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/make.png" alt="Екран «Створити»: оберіть вебсайт, застосунок або гру для відтворення, введіть адресу, оберіть «Чиста кімната» або «Глибокий», опишіть бажане та натисніть «Старт»" width="100%"><br>
      <sub><b>Створення:</b> оберіть, що відтворити, опишіть бажане, натисніть «Старт».</sub>
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/project-game.png" alt="Готовий проєкт гри «Змійка» з усіма виконаними кроками та кнопкою «Грати»" width="100%"><br>
      <sub><b>Готово:</b> грайте в гру або попросіть зміни внизу.</sub>
    </td>
  </tr>
</table>

## Два способи використання

- **Простий** (за замовчуванням): «Що ви хочете створити?» Оберіть вебсайт, застосунок або гру, опишіть,
  натисніть «Старт». Сторінка проєкту показує чотири кроки (Вивчення → Побудова → Перевірка → Готово), що
  робить агент простими словами, картки запитань і схвалень, наскільки схожий результат, а також
  кнопки для відкриття результату чи його теки. Просіть зміни в полі внизу.
  «Просто зазирнути всередину» відкриває ціль для запитань без жодної побудови (у режимі «Глибокий»).
- **Розширений**: повний робочий стіл: усі інструменти (Ctrl/Cmd+K), функції, рядки, псевдо-C,
  дизасемблер, hex, графи викликів, докази, невідомі, завдання, журнали та консоль агента.

Обидва режими керують одним і тим самим рушієм.

## Чиста кімната чи Глибокий режим

- **Чиста кімната** (за замовчуванням): нічого всередині оригіналу не читається: ні код, ні файли, ні
  вихідний код сторінки. Craft Anything працює з тим, що ви можете побачити: зображення, які ви додаєте,
  вебсайт таким, яким його бачить відвідувач (знімки екрана, видимий текст, виміряна розмітка, кольори, шрифти
  та відступи, відкриті меню) і, якщо ви дозволите, знімок вікна застосунку. Інструменти, які заглядали б усередину,
  відхиляються, і повідомляється, як увімкнути Глибокий режим.
- **Глибокий**: використовуються всі інструменти, для вашого приватного користування. Код і файли програми читаються
  вбудованими рушіями (і Ghidra, якщо вона встановлена), JavaScript вебсайту читається, а його стартова
  сторінка спостерігається, і будівельник може користуватися всім цим.

«Чиста кімната» — це правило щодо того, що Craft Anything пропонує і від чого відмовляється. Це не пісочниця
операційної системи: вона не ізолює ваш комп'ютер. Кодувальний агент, який ви запускаєте, усе одно діє від вашого імені,
а те, що він може читати, записувати чи запускати, залежить від його власних дозволів. Які з власних інструментів агента
Craft Anything може відхиляти, залежить від агента; про інструменти Claude Code в чатах і запитаннях дивіться
[`docs/claude-code.md`](docs/claude-code.md).

Перемикайте у заголовку вікна чи в налаштуваннях, командою `settings_set deep_mode true`, або для одного запуску CLI
через `--deep` (чи `--clean-room`).

<p align="center">
  <img src="docs/images/workbench.png" alt="Розширений робочий стіл: список функцій, псевдо-C вибраної функції, агент, що відповідає на запитання викликом інструмента, і журнал доказів" width="100%">
  <br>
  <sub><b>Розширений:</b> функції, псевдо-C, агент і докази за кожною відповіддю.</sub>
</p>

## ШІ

Для побудови потрібен кодувальний агент на вашому комп'ютері. Спершу підтримується **Claude Code**: Craft
Anything запускає вашу власну, немодифіковану програму `claude`, яка використовує ваш власний вхід в обліковий запис; Craft Anything
ніколи не бачить і не обробляє ваш акаунт. Ваше використання підпадає під вашу власну угоду з
Anthropic. Як і чому, дивіться в [docs/claude-code.md](docs/claude-code.md). Адаптер Codex
існує, але ще не перевірений на справжній інсталяції. **GitHub Copilot** може використовувати ваш встановлений
Copilot CLI через ACP: увійдіть окремо командою `copilot login`. **Grok Build** може використовувати вашу
встановлену програму `grok` через ACP (`grok agent stdio`): увійдіть окремо командою `grok login`.
Дивіться [docs/grok.md](docs/grok.md). **Kimi Code CLI** може використовувати вашу встановлену програму `kimi` через
ACP (`kimi acp`): увійдіть окремо командою `kimi login`; його ще не запускали наживо. Інші агенти, що підтримують ACP (Gemini CLI,
Qwen Code, opencode, goose, Hermes, Maki, Devin), можна перемкнути на нього окремо для кожного бекенда; з них Maki
і Devin запускалися наживо (Devin автентифікується збереженим ключем бекенда — його власний вхід через CLI
не рахується через ACP). Anthropic, OpenAI, OpenRouter, xAI (Grok, коли задано `XAI_API_KEY`) і локальні сервери,
сумісні з OpenAI, доступні для запитань і аналізу (Налаштування → ШІ).

## Створено для агентів

Кожен інструмент є також підкомандою CLI та інструментом MCP, тож агент може вивчити ціль або виконати
повну перебудову без застосунку:

```sh
craft-anything-cli commands                                   # усі інструменти, за наборами
craft-anything-cli mcp                                        # віддати їх будь-якому MCP-клієнту
craft-anything-cli rebuild https://example.com "Recreate this website"
```

Результати — це записи доказів із зазначенням достовірності, охоплення та обмежень; великі повертаються
спершу як підсумок і гортаються через `core_evidence_browse`. `craft-anything-cli setup`
підключає Craft Anything до застосунків кодувальних агентів.

## Під капотом

Рушій зворотної розробки на чистому Rust із 320 інструментами (300 у рушії, решта — із шарів ШІ та
налаштування) для нативних програм, .NET, Java, Android, Apple, Electron/JavaScript, вебсайтів,
прошивок, перехоплених пакетів, баз даних і файлів ігор. Його власні декодери, дизасемблер і
декомпілятор працюють без жодної сторонньої програми; Глибокий режим використовує їх усі, а також Ghidra, коли вона
встановлена. Він живить десктопний застосунок (egui), CLI та MCP-сервер, а частини його працюють
у браузері як WebAssembly. Повний список — у [docs/tools.md](docs/tools.md).

## Початок роботи

Потрібен Rust **1.97 або новіший** (цього вимагає залежність; `rustup update`). У Debian чи Ubuntu
десктопному застосунку також потрібно:

```sh
sudo apt-get install build-essential libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev libgtk-3-dev
```

Далі:

```sh
git clone https://github.com/storytold/craft-anything && cd craft-anything
cargo run --release -p craft-anything                # десктопний застосунок
cargo install --path apps/craft-anything-cli         # CLI, як `craft-anything-cli`
craft-anything-cli doctor                            # перевіряє інсталяцію, кодувальних агентів і рушії
```

Для побудови на вашому комп'ютері потрібен кодувальний агент із виконаним входом (див. [ШІ](#ші)); `doctor` скаже, чого
бракує. Перебудова з командного рядка (запитання ставляться в терміналі):

```sh
craft-anything-cli rebuild https://example.com "Recreate this website"
craft-anything-cli rebuild - "A snake game in Rust" --rounds 1
craft-anything-cli rebuild https://example.com "Make the header blue" --continue-in "<project folder>"
craft-anything-cli rebuild - "Add a contact form" --project-folder "<your folder>" --existing edit
```

Нові проєкти потрапляють у `Documents/Craft Anything` (змінюється в Налаштування → Загальні). Кожна тека
проєкту містить `craft.json` (запит, ціль, статус та історія), `capture/` (те, що було
записано із цілі), `app/` (згенерований проєкт), `checks/` (кожне порівняння з
оригіналом), `investigation.cany/` (докази) та `inbox/` (відкриті запитання).

Проєкт можна також почати в обраній вами теці («Обрати теку…» під «Старт» або `--project-folder`).
Якщо в ній уже є файли, ви вказуєте, чим вони є: самим застосунком, який будівельник редагує на місці,
або матеріалом для початку, а застосунок будується в `app/` поруч із ними (Налаштування → Загальні можуть
запам'ятати відповідь). Налаштування → Загальні також показують проєкти з інших тек; видалення теки
лише прибирає її зі списку.

## Статус

> [!IMPORTANT]
> **Статус:** Craft Anything перебуває на ранній альфа-стадії. Що працює сьогодні, що працює частково і що буде далі:
>
> - **Працює сьогодні:** десктопний застосунок (Простий і Розширений), CLI та MCP-сервер; робочий процес
>   Вивчення → Побудова → Перевірка → Готово для вебсайтів, застосунків та ігор із Claude Code як
>   будівельником; перевірки вебсайтів за трьох ширин екрана; перебудови ігор у Unity, Unreal чи Godot; Глибокий
>   режим із Ghidra; згенеровані зображення та 3D-моделі (за вашим бажанням, із власним ключем fal.ai); плагіни (MCP-
>   сервери та WASM-компоненти у збірках з опцією `wasm-plugins`).
> - **Частково готово:** побудова з ключами API та іншими кодувальними агентами (написано, але ще не запускалося наживо),
>   перевірки поведінки застосунків та ігор, кілька інструментів рушія, протестованих лише на заглушках.
> - **Випущено:** публічні релізи з інсталяторами для Windows, macOS, Linux та FreeBSD
>   опубліковано на [сторінці Releases](https://github.com/storytold/craft-anything/releases); вони
>   усе ще альфа.
>
> [docs/STATUS.md](docs/STATUS.md) містить подробиці та спосіб перевірки кожної частини,
> [docs/tool-status.md](docs/tool-status.md) — контрольний список по інструментах, а
> [docs/ROADMAP.md](docs/ROADMAP.md) — план, пункт за пунктом. Будь ласка, створюйте issues або розкажіть нам, що
> зламалося, у [Discord](https://discord.gg/artcraft).

**Відповідальне використання.** Користуйтеся Craft Anything для програмного забезпечення, яким ви володієте або яке вам дозволено досліджувати. Він ніколи не
обходить DRM, входи в акаунти чи античіт. Перебудови відтворюють макет, стиль і поведінку на основі доказів;
агенту вказано не копіювати логотипи, фото чи текст, якщо ви не підтвердите, що володієте ними або маєте
дозвіл.

**Встановлення залежностей запускає код.** Коли будівельник встановлює залежності проєкту, команди
виконуються на вашому комп'ютері, а пакети можуть запускати код під час встановлення. npm типово виконує скрипти
встановлення кожного пакета, а скрипти збірки Rust і вихідні пакети Python запускають власний код налаштування.
Craft Anything питає перед командою такого роду, яку він ще не бачив у цьому проєкті (`npm`, `cargo`…).
Вибір «завжди дозволяти» для `npm` дозволяє виконувати всі наступні команди npm без запиту, тож робіть так лише
для проєкту, залежностям якого ви довіряєте. Щоб встановлювати пакети npm без їхніх скриптів встановлення,
запускайте `npm install --ignore-scripts`.

## Завантаження

На GitHub [остання версія](https://github.com/storytold/craft-anything/releases/latest) містить усі наведені нижче збірки, а [усі релізи](https://github.com/storytold/craft-anything/releases) — попередні версії та їхні нотатки. `<ver>` в іменах файлів — це номер версії, а `SHA256SUMS.txt` містить контрольну суму для кожного файлу.

### Windows

| Збірка | Інсталятор | Портативна |
|---|---|---|
| x64 (64-бітні Intel/AMD) | `craft-anything-<ver>-windows-x64.msi` | `craft-anything-<ver>-windows-x64-portable.zip` |
| arm64 (Snapdragon та інші ARM-ПК) | `craft-anything-<ver>-windows-arm64.msi` | `craft-anything-<ver>-windows-arm64-portable.zip` |

Інсталятори та виконувані файли підписані кодовим підписом. Портативний zip зберігає свої налаштування поруч із застосунком.

### macOS

| Збірка | Файл | Примітки |
|---|---|---|
| Застосунок, універсальний (Apple silicon + Intel) | `craft-anything-<ver>-macos-universal.dmg` | Підписано та нотаризовано |
| Інструмент командного рядка, універсальний | `craft-anything-cli-<ver>-macos-universal.zip` | Підписано та нотаризовано; потребує онлайн-перевірки, тож краще користуватися копією всередині застосунку (нижче) |

Версії після 0.2.0 містять інструмент командного рядка всередині застосунку, тож окремий
zip для збірок не потрібен. Щоб користуватися командним рядком, зробіть посилання на копію всередині застосунку. Вона покривається
власною нотаризацією застосунку, тож macOS відкриває її без онлайн-перевірки:

```sh
mkdir -p ~/.local/bin
ln -sf "/Applications/Craft Anything.app/Contents/MacOS/craft-anything-cli" ~/.local/bin/craft-anything-cli
~/.local/bin/craft-anything-cli --version
```

Це припускає, що застосунок лежить у `/Applications`; якщо у вас він деінде, підставте цей шлях
у команду (домашню теку пишіть як `$HOME`, наприклад `"$HOME/Applications/Craft Anything.app/…"`:
`~` не розкривається всередині лапок). `ln -sf` замінює `craft-anything-cli`, що вже лежить у `~/.local/bin`, наприклад
той, що з zip. Посилання перестає працювати, якщо ви переміщуєте чи перейменовуєте застосунок; виконайте команду знову з новим
місцем.

Окремий zip потрібен лише для використання командного рядка без застосунку. Завантаження zip через браузер може
зупинитися з повідомленням «Apple could not verify craft-anything-cli» (окрема програма не може нести з собою
нотаризацію, тож macOS мусить перевірити її онлайн). Завантаження з терміналу таким чином не
перевіряється, тож скористайтеся цим:

```sh
ver=0.2.0   # змініть на потрібну вам версію
curl -fLO "https://github.com/storytold/craft-anything/releases/download/v$ver/craft-anything-cli-$ver-macos-universal.zip"
ditto -x -k "craft-anything-cli-$ver-macos-universal.zip" .
mkdir -p ~/.local/bin
mv "craft-anything-cli-$ver-macos-universal/craft-anything-cli" ~/.local/bin/
~/.local/bin/craft-anything-cli --version
```

Щоб запускати його просто як `craft-anything-cli`, додайте `~/.local/bin` до `PATH`.

Якщо у вас уже є заблокована копія, натисніть «Готово» (а не «Перемістити в Смітник»), потім виконайте
`xattr -d com.apple.quarantine <шлях до craft-anything-cli>` або дозвольте її в Системні налаштування →
Конфіденційність і безпека → «Все одно відкрити».

#### Перевірка, що завантаження для Mac підписане й нотаризоване

Кожен реліз для Mac підписано сертифікатом Developer ID і нотаризовано Apple. Щоб перевірити завантаження
самостійно, виконайте це в Терміналі (замініть `<ver>` на версію, а шляхи — на свої):

```sh
# Образ диска: «accepted» і «source=Notarized Developer ID» означають, що перевірку пройдено
spctl --assess --type open --context context:primary-signature -v "craft-anything-<ver>-macos-universal.dmg"
# Квиток нотаризації прикріплено: виводить "The validate action worked!"
xcrun stapler validate "craft-anything-<ver>-macos-universal.dmg"

# Застосунок, після відкриття образу диска: підпис має успішно перевірятися
codesign --verify --deep --strict --verbose=2 "/Volumes/<назва образу диска>/Craft Anything.app"
spctl --assess --type execute --verbose "/Volumes/<назва образу диска>/Craft Anything.app"

# Інструмент командного рядка: окрема програма не може нести квиток, тож macOS перевіряє його онлайн
codesign --verify --strict --verbose=2 ~/.local/bin/craft-anything-cli
codesign -dv --verbose=4 ~/.local/bin/craft-anything-cli 2>&1 | grep Authority
```

Рядки `Authority` мають називати сертифікат «Developer ID Application». Якщо перевірка не пройшла, не
запускайте файл; повідомте про це з виводом команд і тегом релізу.

### Linux

| Формат | x86_64 | aarch64 (ARM64) | Примітки |
|---|---|---|---|
| AppImage | `craft-anything-<ver>-linux-x86_64.AppImage` | `craft-anything-<ver>-linux-aarch64.AppImage` | Працює будь-де; оновлюється сам через [AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate) (файли `.zsync`) |
| Flatpak | `craft-anything-<ver>-linux-x86_64.flatpak` | `craft-anything-<ver>-linux-aarch64.flatpak` | Працює в пісочниці, тому не може запустити браузер на вашому комп'ютері (потрібен для вивчення вебсайтів) або користуватися компіляторами й тулчейнами вашого комп'ютера (Rust, компілятор C, Unity чи Unreal), потрібними для побудови: для цього скористайтеся іншим пакетом; `flatpak install --user <файл>` |
| Debian/Ubuntu | `craft-anything-<ver>-linux-x86_64.deb` | `craft-anything-<ver>-linux-aarch64.deb` | |
| Fedora/RHEL/openSUSE | `craft-anything-<ver>-linux-x86_64.rpm` | `craft-anything-<ver>-linux-aarch64.rpm` | |
| Tarball | `craft-anything-<ver>-linux-x86_64.tar.gz` | `craft-anything-<ver>-linux-aarch64.tar.gz` | Розпакуйте будь-де |

Збірки для RISC-V (riscv64) доступні як `craft-anything-<ver>-linux-riscv64.tar.gz`, `craft-anything-<ver>-linux-riscv64.deb` і `craft-anything-<ver>-linux-riscv64.rpm`.

AppImage містить і CLI: запустіть `<AppImage> --cli <команда>` (наприклад
`<AppImage> --cli mcp` для MCP-клієнта) або створіть посилання на AppImage з іменем
`craft-anything-cli` і запускайте його.

### FreeBSD

Поточна мінімальна підтримувана версія FreeBSD — 15.1. Поточні готові архіви
зібрано під FreeBSD 15.1-STABLE; старіші версії FreeBSD не підтримуються.

| Збірка | Файл |
|---|---|
| x86_64 | `craft-anything-<ver>-freebsd-x86_64.tar.gz` |
| aarch64 (ARM64) | `craft-anything-<ver>-freebsd-aarch64.tar.gz` |

### Web (WebAssembly)

| Збірка | Файл | Примітки |
|---|---|---|
| Переглядач у браузері | `craft-anything-web-<ver>.zip` | Розпізнає, чим є файл, у браузері (файл ніколи його не залишає); розмістіть теку на будь-якому статичному вебсервері ([packaging/web/README.md](packaging/web/README.md)) |

<br>

<p align="center">
  <a href="https://discord.gg/artcraft"><img alt="Приєднуйтесь до спільноти ArtCraft у Discord" src="https://img.shields.io/badge/Join%20us%20on%20Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" height="40"></a>
</p>

<h3 align="center">Приходьте творити разом із нами</h3>

<p align="center">
  Наш Discord — це місце, де збираються митці всіх напрямів: ті, хто малює, фотографує, ілюструє, монтує
  фільми, верстає, і ті, хто ще шукає, що їм до вподоби створювати. Діліться тим, над чим працюєте,
  просіть допомоги, розповідайте, що зламалося, або що ви хотіли б від цих інструментів.
  Яким би не було ваше мистецтво і як би довго ви цим не займалися, вам тут раді.
</p>

<p align="center">
  <a href="https://discord.gg/artcraft"><b>discord.gg/artcraft</b></a> ·
  <a href="https://getartcraft.com/">getartcraft.com</a> ·
  <a href="https://getartcraft.com/apps">Застосунки Craft</a> ·
  <a href="https://github.com/storytold/craft-anything">Craft Anything</a>
</p>

---

## Набір застосунків Craft

| | Застосунок | Для чого | Код | Докладніше |
|:-:|---|---|---|---|
| <img src="https://raw.githubusercontent.com/storytold/photocraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.photocraft.png" alt="" width="32" height="32"> | **PhotoCraft** | Редагування зображень: шари, маски, текст і справжні файли PSD | [GitHub](https://github.com/storytold/photocraft) | [Вебсайт](https://getartcraft.com/apps/photocraft) |
| <img src="https://raw.githubusercontent.com/storytold/vectorcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.vectorcraft.png" alt="" width="32" height="32"> | **VectorCraft** | Векторна ілюстрація | [GitHub](https://github.com/storytold/vectorcraft) | [Вебсайт](https://getartcraft.com/apps/vectorcraft) |
| <img src="https://raw.githubusercontent.com/storytold/filmcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.filmcraft.png" alt="" width="32" height="32"> | **FilmCraft** | Відеомонтаж, колір і звук | [GitHub](https://github.com/storytold/filmcraft) | [Вебсайт](https://getartcraft.com/apps/filmcraft) |
| <img src="https://raw.githubusercontent.com/storytold/lightcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.lightcraft.png" alt="" width="32" height="32"> | **LightCraft** | Фотобібліотека та обробка RAW | [GitHub](https://github.com/storytold/lightcraft) | [Вебсайт](https://getartcraft.com/apps/lightcraft) |
| <img src="https://raw.githubusercontent.com/storytold/pdfcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.pdfcraft.png" alt="" width="32" height="32"> | **PdfCraft** | Читання, впорядкування та захист PDF | [GitHub](https://github.com/storytold/pdfcraft) | [Вебсайт](https://getartcraft.com/apps/pdfcraft) |
| <img src="https://raw.githubusercontent.com/storytold/effectcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.effectcraft.png" alt="" width="32" height="32"> | **EffectCraft** | Моушн-графіка та візуальні ефекти | [GitHub](https://github.com/storytold/effectcraft) | [Вебсайт](https://getartcraft.com/apps/effectcraft) |
| <img src="https://raw.githubusercontent.com/storytold/designcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.designcraft.png" alt="" width="32" height="32"> | **DesignCraft** | Верстка сторінок і видавнича справа | [GitHub](https://github.com/storytold/designcraft) | [Вебсайт](https://getartcraft.com/apps/designcraft) |
| <img src="https://raw.githubusercontent.com/storytold/figcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.figcraft.png" alt="" width="32" height="32"> | **FigCraft** | Дизайн інтерфейсів і прототипування | [GitHub](https://github.com/storytold/figcraft) | [Вебсайт](https://getartcraft.com/apps/figcraft) |
| <img src="https://raw.githubusercontent.com/storytold/wordcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.wordcraft.png" alt="" width="32" height="32"> | **WordCraft** | Текстовий процесор і документи | [GitHub](https://github.com/storytold/wordcraft) | [Вебсайт](https://getartcraft.com/apps/wordcraft) |
| <img src="https://raw.githubusercontent.com/storytold/soundcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.soundcraft.png" alt="" width="32" height="32"> | **SoundCraft** | Запис і редагування аудіо | [GitHub](https://github.com/storytold/soundcraft) | [Вебсайт](https://getartcraft.com/apps/soundcraft) |
| <img src="https://raw.githubusercontent.com/storytold/deckcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.deckcraft.png" alt="" width="32" height="32"> | **DeckCraft** | Презентації та слайди | [GitHub](https://github.com/storytold/deckcraft) | [Вебсайт](https://getartcraft.com/apps/deckcraft) |
| <img src="https://raw.githubusercontent.com/storytold/cadcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.cadcraft.png" alt="" width="32" height="32"> | **CADCraft** | Автоматизоване проєктування (CAD) | [GitHub](https://github.com/storytold/cadcraft) | [Вебсайт](https://getartcraft.com/apps/cadcraft) |
| <img src="https://raw.githubusercontent.com/storytold/gridcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.gridcraft.png" alt="" width="32" height="32"> | **GridCraft** | Електронні таблиці та дані | [GitHub](https://github.com/storytold/gridcraft) | [Вебсайт](https://getartcraft.com/apps/gridcraft) |
| <img src="https://raw.githubusercontent.com/storytold/texturecraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.texturecraft.png" alt="" width="32" height="32"> | **TextureCraft** | Малювання 3D-текстур | [GitHub](https://github.com/storytold/texturecraft) | [Вебсайт](https://getartcraft.com/apps/texturecraft) |
| <img src="https://raw.githubusercontent.com/storytold/materialcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.materialcraft.png" alt="" width="32" height="32"> | **MaterialCraft** | Вузлові процедурні матеріали | [GitHub](https://github.com/storytold/materialcraft) | [Вебсайт](https://getartcraft.com/apps/materialcraft) |
| <img src="https://raw.githubusercontent.com/storytold/craft-anything/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.craft-anything.png" alt="" width="32" height="32"> | **Craft Anything** | Дізнайтеся, як працює будь-яке ПЗ, а потім створіть своє | [GitHub](https://github.com/storytold/craft-anything) | [Вебсайт](https://getartcraft.com/apps/craft-anything) |
| <img src="https://raw.githubusercontent.com/tangency-labs/solidcraft/main/assets/icons/app/linux/exports/hicolor/64x64/apps/io.tangencylabs.solidcraft.png" alt="" width="32" height="32"> | **SolidCraft** | Параметричний 3D CAD від Tangency Labs (застосунок спільноти) | [GitHub](https://github.com/tangency-labs/solidcraft) | |
| <img src="https://raw.githubusercontent.com/storytold/anicraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.anicraft.png" alt="" width="32" height="32"> | **AniCraft** | 2D векторна анімація | [GitHub: AniCraft](https://github.com/storytold/anicraft) | [Вебсайт](https://getartcraft.com/apps/anicraft) |
|  | **ArtCraft** | Створення зображень і відео за допомогою ШІ | [GitHub: ArtCraft](https://github.com/storytold/artcraft) | [Вебсайт](https://getartcraft.com/) |
| <img src="https://raw.githubusercontent.com/storytold/craft-launcher/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.artcraft-launcher.png" alt="" width="32" height="32"> | **ArtCraft Launcher** | Пошук і встановлення застосунків Craft | [GitHub: ArtCraft Launcher](https://github.com/storytold/craft-launcher) | [Релізи](https://github.com/storytold/craft-launcher/releases) |
| <img src="https://raw.githubusercontent.com/storytold/fontcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.fontcraft.png" alt="" width="32" height="32"> | **FontCraft** | Перегляд, порівняння та керування шрифтами | [GitHub: FontCraft](https://github.com/storytold/fontcraft) |  |
| <img src="https://raw.githubusercontent.com/storytold/loopcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.loopcraft.png" alt="" width="32" height="32"> | **LoopCraft** | Біти, патерни та пісні | [GitHub: LoopCraft](https://github.com/storytold/loopcraft) |  |
| <img src="https://raw.githubusercontent.com/storytold/stencilcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.stencilcraft.png" alt="" width="32" height="32"> | **StencilCraft** | Дизайн трафаретів і підготовка до різання | [GitHub: StencilCraft](https://github.com/storytold/stencilcraft) |  |


## Ліцензія та подяки

Craft Anything має подвійну ліцензію: [MIT](LICENSE-MIT) або [Apache-2.0](LICENSE-APACHE), на ваш вибір.
Copyright (c) 2026 ArtCraft Team та учасники Craft Anything ([CONTRIBUTORS.md](CONTRIBUTORS.md)). Обов'язкові повідомлення містяться в [NOTICE](NOTICE).

Вбудовані шрифти, іконки, зображення та інші ресурси зберігають власні відкриті ліцензії; кожен із них перелічено
з автором, джерелом і ліцензією в [ATTRIBUTION.md](ATTRIBUTION.md).

Знімки екрана показують зразкові проєкти, створені спеціально для них: example.com, гру «Змійка» та невелику
програму-калькулятор.

Назва ArtCraft, словесний знак і логотипи в [`docs/brand/`](docs/brand/) є торговельними марками
ArtCraft Team і не охоплюються цією ліцензією. Їх можна використовувати лише без змін і лише
як частину цього репозиторію та Craft Anything, відповідно до [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt).
Форки та змінені версії мають їх прибрати.

<p align="center">
  <a href="https://getartcraft.com/"><img alt="ArtCraft" src="docs/brand/artcraft-mark.svg" width="28"></a><br>
  <sub>Створено командою та спільнотою <a href="https://getartcraft.com/">ArtCraft</a>.</sub>
</p>
<h1 align="center">
  <img src="public/mangodisk.svg" width="40" alt="Значок програми MangoDisk"> MangoDisk
</h1>

<p align="center">Відкрита програма для очищення та аналізу дискового простору в <b>macOS</b>, <b>Windows</b> і <b>Linux</b></p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · Українська
</p>

<p align="center">
  <a href="https://github.com/harry0703/MangoDisk/releases/latest"><img alt="Остання версія" src="https://img.shields.io/github/v/release/harry0703/MangoDisk?display_name=tag&sort=semver"></a>
  <img alt="Підтримка macOS" src="https://img.shields.io/badge/macOS-supported-111827?logo=apple&logoColor=white">
  <img alt="Підтримка Windows" src="https://img.shields.io/badge/Windows-supported-2563eb?logo=windows&logoColor=white">
  <img alt="Підтримка Linux" src="https://img.shields.io/badge/Linux-supported-f59e0b?logo=linux&logoColor=white">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24c8db?logo=tauri&logoColor=white">
  <img alt="Ядро на Rust" src="https://img.shields.io/badge/core-Rust-b7410e?logo=rust&logoColor=white">
</p>

<p align="center">
  <a href="https://mangodisk.app/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-00-overview.jpg?ver=3.0.0">
      <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-00-overview.jpg?ver=3.0.0">
      <img src="https://assets.mangodisk.app/images/screenshots/en/light-00-overview.jpg?ver=3.0.0" width="1200" alt="Панель огляду MangoDisk">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://mangodisk.app/download">
    <img src="https://img.shields.io/badge/Download%20MangoDisk-238636?style=for-the-badge" alt="Завантажити MangoDisk">
  </a>
  <br>
  <a href="https://github.com/harry0703/MangoDisk/releases/latest">Випуски на GitHub</a> · <a href="#завантаження-та-встановлення">Інструкція зі встановлення</a>
</p>

## Можливості MangoDisk

### Сховище

#### 1. Глибоке очищення

Знаходить кеші, артефакти збирання та локальні моделі ШІ, які залишають програми й інструменти розробника, навіть у прихованих папках.

- **Системні та користувацькі кеші**: тимчасові системні файли, діагностичні дані та кеші, які можна створити заново.
- **Кеші програм**: кеші, журнали, пакети оновлень і тимчасові файли, які залишають програми.
- **Дані браузерів**: кеші й тимчасові вебдані Chrome, Edge, Firefox, Brave, Arc, Opera та інших браузерів.
- **Інструменти розробника та Xcode**: кеші менеджерів пакетів, IDE і компіляторів, а також дані розробки Xcode.
- **Кеші контейнерів**: невикористані кеші збирання та інші дані, які Docker і подібні інструменти можуть створити заново.
- **Артефакти збирання проєктів**: залежності, кеші та каталоги збирання проєктів Node.js, Rust, Gradle, Swift, Python, .NET, Godot, CMake та інших, які можна відновити.
- **Інструменти ШІ**: кеші, старі журнали й тимчасові завантаження ChatGPT, Codex, Claude і подібних програм.
- **Моделі ШІ**: показує, скільки місця займають локальні моделі Ollama, LM Studio, Hugging Face і ComfyUI. Ви самі вибираєте, які моделі видалити. Видалені моделі доведеться завантажити знову, якщо вони знадобляться.
- **Оптимізація програм**: зменшує розмір підтримуваних програм, не порушуючи їхньої роботи.

Почніть із рекомендованих елементів або перегляньте їх по одному. Перед очищенням видно, скільки місця можна звільнити.

#### 2. Очищення великих файлів

Знаходить файли, які займають найбільше місця, від старих інсталяторів до відео й архівів, без пошуку вручну по папках.

#### 3. Очищення дублікатів

MangoDisk порівнює вміст файлів і знаходить точні дублікати, навіть якщо назви файлів різні. Розумний вибір залишає щонайменше одну копію в кожній групі.

#### 4. Аналіз дискового простору

##### Розподіл простору

Показує, на що витрачається місце на диску. Перемикайтеся між **картою-деревом** і **кільцевою діаграмою**, задавайте глибину папок і переходьте за списком файлів до найбільших папок і файлів.

##### Зміни простору

Не розумієте, куди зникло вільне місце? Увімкніть історію сканувань і порівняйте два сканування того самого диска або папки, щоб побачити, що збільшилося, а що зменшилося. Після очищення проскануйте ще раз, щоб перевірити, де звільнилося місце.

### Приватність і безпека

#### 5. Очищення слідів

Очищає історію переглядів і пошуку, файли cookie, нещодавні елементи та вміст буфера обміну, щоб видалити сліди активності, які залишають браузери, програми й система.

### Системні інструменти

#### 6. Видалення програм і залишків

Видаляє програми разом із їхніми кешами, параметрами та залишковими файлами. MangoDisk особливо обережно поводиться з розташуваннями, де можуть бути особисті файли.

#### 7. Керування автозапуском

Вимкніть непотрібні елементи автозапуску, щоб система завантажувалася швидше, а фонова активність зменшилася. Їх можна знову ввімкнути будь-коли.

#### 8. Оптимізація системи

Налаштовує параметри системи для кращої продуктивності, більшої приватності або під ваш спосіб роботи.

#### 9. Обслуговування системи

Виправляє поширені проблеми з пошуком, значками, звуком або мережевими підключеннями без ручного пошуку причин і запуску команд.

#### 10. Контекстні меню (Windows)

Переглядайте пункти контекстного меню за розташуванням або програмою. Вимикайте, відновлюйте чи видаляйте підтримувані пункти та налаштовуйте меню для окремих типів файлів.

Додавайте ярлики для щоденних дій, як-от копіювання шляху, відкриття термінала чи запуск системних інструментів.

### Активність

#### 11. Історія операцій

Переглядайте минулі очищення та зміни системи: скільки місця звільнено, які дії завершено й що ще потребує уваги.

## Моніторинг системи

Відстежуйте активність процесора, графічного процесора, пам’яті, мережі та дисків у реальному часі. На підтримуваному обладнанні можна переглядати температуру, енергоспоживання, стан акумулятора та стан дисків.

Стежте за системою з рядка меню, панелі завдань, системного трею або плаваючого вікна на робочому столі. Ви самі вибираєте, які показники відображати та як вони виглядають.

## Пояснення ШІ

Не впевнені, для чого потрібен елемент або на що вплине його зміна? Попросіть пояснення поруч з елементом. Воно спирається на опис елемента та результати сканування й пояснює його призначення та те, що варто врахувати перед дією.

Доступно для вбудованих правил глибокого очищення, очищення слідів, керування автозапуском, оптимізації та обслуговування системи.

## Знімки екрана

<p align="center">
  <strong>Глибоке очищення</strong><br>
  <sub>Очищення накопичених кешів, артефактів збирання та непотрібних моделей ШІ</sub>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-01-deep-cleanup.jpg?ver=3.0.0">
    <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-01-deep-cleanup.jpg?ver=3.0.0">
    <img src="https://assets.mangodisk.app/images/screenshots/en/light-01-deep-cleanup.jpg?ver=3.0.0" width="1200" alt="Інтерфейс глибокого очищення MangoDisk">
  </picture>
</p>

<p align="center">
  <strong>Розподіл простору</strong><br>
  <sub>Дізнайтеся, на що витрачається місце, і знайдіть найбільші файли та папки</sub>
</p>

<p align="center">
  <a href="https://assets.mangodisk.app/images/screenshots/en/light-05-disk-space-analysis.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-05-disk-space-analysis.jpg?ver=3.0.0">
      <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-05-disk-space-analysis.jpg?ver=3.0.0">
      <img src="https://assets.mangodisk.app/images/screenshots/en/light-05-disk-space-analysis.jpg?ver=3.0.0" width="1200" alt="Інтерфейс аналізу дискового простору MangoDisk">
    </picture>
  </a>
</p>

<p align="center">
  <strong>Зміни простору</strong><br>
  <sub>Порівняйте два сканування, щоб побачити, де змінилося використання диска</sub>
</p>

<p align="center">
  <a href="https://assets.mangodisk.app/images/screenshots/en/light-05-disk-space-analysis-space-changes.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-05-disk-space-analysis-space-changes.jpg?ver=3.0.0">
      <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-05-disk-space-analysis-space-changes.jpg?ver=3.0.0">
      <img src="https://assets.mangodisk.app/images/screenshots/en/light-05-disk-space-analysis-space-changes.jpg?ver=3.0.0" width="1200" alt="Порівняння двох сканувань у поданні змін простору MangoDisk">
    </picture>
  </a>
</p>

<p align="center">
  <strong>Моніторинг системи</strong><br>
  <sub>Активність процесора, пам’яті, мережі та дисків з одного погляду</sub>
</p>

<p align="center">
  <a href="https://assets.mangodisk.app/images/screenshots/en/light-system-monitoring-cpu-memory-disk.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-system-monitoring-cpu-memory-disk.jpg?ver=3.0.0">
      <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-system-monitoring-cpu-memory-disk.jpg?ver=3.0.0">
      <img src="https://assets.mangodisk.app/images/screenshots/en/light-system-monitoring-cpu-memory-disk.jpg?ver=3.0.0" width="1200" alt="Рядок меню macOS і монітори процесора, пам’яті та дисків MangoDisk">
    </picture>
  </a>
</p>

<table>
  <tr>
    <td width="50%" align="center">
      <strong>Очищення великих файлів</strong><br>
      <sub>Знаходьте файли, які займають найбільше місця</sub><br><br>
      <a href="https://assets.mangodisk.app/images/screenshots/en/light-02-large-file-cleanup.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-02-large-file-cleanup.jpg?ver=3.0.0">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-02-large-file-cleanup.jpg?ver=3.0.0">
          <img src="https://assets.mangodisk.app/images/screenshots/en/light-02-large-file-cleanup.jpg?ver=3.0.0" width="100%" alt="Інтерфейс очищення великих файлів MangoDisk">
        </picture>
      </a>
    </td>
    <td width="50%" align="center">
      <strong>Очищення дублікатів</strong><br>
      <sub>Видаляйте точні дублікати, залишаючи щонайменше одну копію в групі</sub><br><br>
      <a href="https://assets.mangodisk.app/images/screenshots/en/light-03-duplicate-cleanup.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-03-duplicate-cleanup.jpg?ver=3.0.0">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-03-duplicate-cleanup.jpg?ver=3.0.0">
          <img src="https://assets.mangodisk.app/images/screenshots/en/light-03-duplicate-cleanup.jpg?ver=3.0.0" width="100%" alt="Інтерфейс очищення дублікатів MangoDisk">
        </picture>
      </a>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <strong>Керування автозапуском</strong><br>
      <sub>Вимикайте непотрібні елементи автозапуску</sub><br><br>
      <a href="https://assets.mangodisk.app/images/screenshots/en/light-06-startup-items.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-06-startup-items.jpg?ver=3.0.0">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-06-startup-items.jpg?ver=3.0.0">
          <img src="https://assets.mangodisk.app/images/screenshots/en/light-06-startup-items.jpg?ver=3.0.0" width="100%" alt="Інтерфейс керування автозапуском MangoDisk">
        </picture>
      </a>
    </td>
    <td width="50%" align="center">
      <strong>Видалення програм і залишків</strong><br>
      <sub>Видаляйте програми та файли, які вони залишають</sub><br><br>
      <a href="https://assets.mangodisk.app/images/screenshots/en/light-04-app-uninstaller.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-04-app-uninstaller.jpg?ver=3.0.0">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-04-app-uninstaller.jpg?ver=3.0.0">
          <img src="https://assets.mangodisk.app/images/screenshots/en/light-04-app-uninstaller.jpg?ver=3.0.0" width="100%" alt="Інтерфейс видалення програм MangoDisk">
        </picture>
      </a>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <strong>Оптимізація системи</strong><br>
      <sub>Налаштовуйте параметри системи для продуктивності, приватності та щоденної роботи</sub><br><br>
      <a href="https://assets.mangodisk.app/images/screenshots/en/light-07-system-optimization.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-07-system-optimization.jpg?ver=3.0.0">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-07-system-optimization.jpg?ver=3.0.0">
          <img src="https://assets.mangodisk.app/images/screenshots/en/light-07-system-optimization.jpg?ver=3.0.0" width="100%" alt="Інтерфейс оптимізації системи MangoDisk">
        </picture>
      </a>
    </td>
    <td width="50%" align="center">
      <strong>Обслуговування системи</strong><br>
      <sub>Виправляйте поширені проблеми системи</sub><br><br>
      <a href="https://assets.mangodisk.app/images/screenshots/en/light-08-system-maintenance.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-08-system-maintenance.jpg?ver=3.0.0">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-08-system-maintenance.jpg?ver=3.0.0">
          <img src="https://assets.mangodisk.app/images/screenshots/en/light-08-system-maintenance.jpg?ver=3.0.0" width="100%" alt="Інтерфейс обслуговування системи MangoDisk">
        </picture>
      </a>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <strong>Очищення слідів</strong><br>
      <sub>Очищайте сліди активності, які залишають браузери, програми й система</sub><br><br>
      <a href="https://assets.mangodisk.app/images/screenshots/en/light-09-privacy-cleanup.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-09-privacy-cleanup.jpg?ver=3.0.0">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-09-privacy-cleanup.jpg?ver=3.0.0">
          <img src="https://assets.mangodisk.app/images/screenshots/en/light-09-privacy-cleanup.jpg?ver=3.0.0" width="100%" alt="Інтерфейс очищення слідів MangoDisk">
        </picture>
      </a>
    </td>
  </tr>
</table>

## Безпека та правила очищення

> [!IMPORTANT]
> **Для MangoDisk безпека даних — понад усе.**
>
> Правила очищення та оптимізації системи з’являються в програмі лише після того, як межі їхньої безпечної роботи визначено й перевірено на реальних системах.

Сканування за замовчуванням працює лише в режимі читання. Перед інтерактивним очищенням, видаленням файлів, видаленням програм або змінами системи MangoDisk показує, що саме зміниться, і просить підтвердження. Результати зберігаються в історії операцій.

Оптимізація системи застосовує лише вбудовані перевірені параметри. Після застосування MangoDisk перевіряє параметр, а заздалегідь попереджає про ризики, потребу в правах адміністратора або перезапуск.

MangoDisk підтримує власні правила очищення. Сторонні проєкти можуть підказати, що варто дослідити, але кожне нове правило перевіряється за надійними джерелами й тестується на реальних системах, перш ніж його буде додано.

Правила та історія їхніх змін відкриті. [Переглянути правила очищення MangoDisk](https://github.com/harry0703/MangoDisk/tree/main/src-tauri/crates/mangodisk-core/rules).

### Перш ніж почати

> [!CAUTION]
>
> 1. Очищення, остаточне видалення та видалення програм можуть бути незворотними. Перевірте вибрані елементи та створіть резервну копію важливих даних, перш ніж продовжити.
> 2. Перед обслуговуванням системи або зміною автозапуску чи параметрів системи з’ясуйте, для чого потрібен елемент і що може змінитися.
> 3. Деякі оптимізації системи можуть вплинути на безпеку, приватність, час роботи від акумулятора або оновлення системи.

## Завантаження та встановлення

Завантажте MangoDisk з [офіційної сторінки завантаження](https://mangodisk.app/download) або з [випусків на GitHub](https://github.com/harry0703/MangoDisk/releases/latest), а потім виконайте інструкції для своєї операційної системи нижче.

### macOS

**Вимоги:** macOS Monterey 12.5 або новіша.

**Встановлення через Homebrew:**

```sh
brew install --cask harry0703/tap/mangodisk
```

**Встановлення вручну:** завантажте DMG з [офіційної сторінки завантаження](https://mangodisk.app/download), відкрийте його та перетягніть MangoDisk у папку «Програми».

### Windows

**Вимоги:** 64-розрядна Windows 10 або новіша.

**Встановлення через PowerShell:**

```powershell
irm https://get.mangodisk.app | iex
```

**Встановлення через WinGet:**

```powershell
winget install --id MangoDisk.MangoDisk --exact --source winget
```

**Встановлення вручну:** завантажте інсталятор для Windows з [офіційної сторінки завантаження](https://mangodisk.app/download) і дотримуйтеся вказівок установлення.

### Linux

**Рекомендовано:** Ubuntu 22.04 LTS або новіша, x64 чи ARM64.

Доступні пакети `.deb` та AppImage. Сумісність з іншими дистрибутивами Linux залежить від їхніх системних бібліотек і середовища робочого столу.

**Встановлення через Homebrew:** потрібні свіжа версія Homebrew і середовище робочого столу.

```sh
brew install --cask harry0703/tap/mangodisk
```

**Встановлення з термінала (Debian/Ubuntu):** ця команда визначає архітектуру та встановлює найновіший відповідний пакет `.deb`.

```sh
curl -fsSL https://get.mangodisk.app/linux | bash
```

**Встановлення вручну:** виберіть пакет для своєї архітектури на [офіційній сторінці завантаження](https://mangodisk.app/download).

- **Debian/Ubuntu:** встановіть пакет `.deb` для своєї архітектури.
- **Інші дистрибутиви:** спробуйте AppImage: зробіть файл виконуваним і запустіть його.

## Інтерфейс командного рядка (CLI)

Запускайте MangoDisk з термінала або скрипта з тим самим механізмом очищення, що й у настільній програмі.

### macOS

**Встановлення через Homebrew:**

```sh
brew install harry0703/tap/mangodisk-cli
```

### Windows

**Встановлення через PowerShell:**

```powershell
irm https://get.mangodisk.app/cli | iex
```

**Встановлення через WinGet:**

```powershell
winget install --id MangoDisk.CLI --exact --source winget
```

### Linux

Готових автономних збірок CLI для Linux поки немає. Зберіть CLI самостійно за інструкцією [«Збирання з вихідного коду»](#збирання-з-вихідного-коду) нижче.

### Приклади використання

Якщо команда `mangodisk` недоступна одразу після встановлення, відкрийте новий термінал і перевірте встановлення:

```sh
mangodisk --version
```

Поширені команди:

```sh
# Просканувати та показати дані, які можна очистити, нічого не змінюючи
mangodisk clean

# Застосувати ті самі розумні рекомендації, що й у настільній програмі
mangodisk clean --apply

# Попередньо переглянути всі доступні для вибору дані, нічого не видаляючи
mangodisk clean --apply --selection all --dry-run

# Вивести результат у машинозчитуваному форматі JSON
mangodisk clean --format json --no-progress
```

За замовчуванням `mangodisk clean` сканує лише в режимі читання. Щоб підтвердити очищення в неінтерактивному середовищі, передайте `--yes`. Щоб переглянути всі параметри, виконайте таку команду:

```sh
mangodisk clean --help
```

## Підтримати MangoDisk

MangoDisk безкоштовна, відкрита й без реклами. Усі основні функції безкоштовні для особистого та комерційного використання за ліцензією GPL-3.0.

Якщо MangoDisk вам корисна, [станьте прихильником](https://mangodisk.app/supporter), щоб підтримати подальшу розробку й отримати доступ до розміщеної служби ШІ MangoDisk.

## Збирання з вихідного коду

### Вимоги

- Node.js 24 LTS
- pnpm 11.13.1
- Стабільна версія Rust

Залежності для окремих платформ описано у [вимогах Tauri 2](https://v2.tauri.app/start/prerequisites/).

### Отримання вихідного коду та запуск настільної програми

```sh
git clone https://github.com/harry0703/MangoDisk.git
cd MangoDisk
pnpm install --frozen-lockfile
pnpm tauri:dev
```

### Запуск обов’язкових перевірок

```sh
pnpm check
cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-core
```

### Збирання інсталятора настільної програми

```sh
pnpm tauri:build
```

### Збирання CLI

```sh
pnpm cli:build
```

Локальні збірки призначені для розробки та перевірки. Підписування випусків, нотаризацію та метадані оновлень забезпечує офіційний процес випуску.

## Участь у розробці

Запрошуємо повідомляти про проблеми, пропонувати правила очищення, виправлення та нові функції. Перш ніж почати, прочитайте [`CONTRIBUTING.md`](CONTRIBUTING.md) і [`AGENTS.md`](AGENTS.md).

Звичайне покриття очищення слід додавати як декларативні правила TOML, що перевіряються під час збирання. Схему правил, обмеження безпеки та інструкції з перевірки описано в [`src-tauri/crates/mangodisk-core/rules/README.md`](src-tauri/crates/mangodisk-core/rules/README.md).

Перш ніж надсилати зміни, виконайте щонайменше:

```sh
pnpm check
cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-core
```

Про вразливості безпеки повідомляйте приватно через GitHub Security Advisories, як описано в [`SECURITY.md`](SECURITY.md). Не відкривайте публічних issue щодо вразливостей безпеки.

## Технологічний стек

- [Tauri 2](https://tauri.app/): середовище виконання настільної програми та інтеграція із системою
- [Rust](https://www.rust-lang.org/): сканування, доступ до файлової системи, перевірки безпеки та виконання очищення
- [Vue 3](https://vuejs.org/) і [TypeScript](https://www.typescriptlang.org/): інтерфейс настільної програми

## Ліцензія

MangoDisk — відкрита програма за ліцензією [GNU General Public License v3.0](https://github.com/harry0703/MangoDisk/blob/main/LICENSE). Сторонні компоненти розповсюджуються на умовах власних ліцензій.

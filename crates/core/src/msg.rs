//! User-facing strings shared by GTK, the in-game editor and accessibility.
use crate::i18n::Text;

pub const UP: Text = Text::new("Вверх", "Up");
pub const LEFT: Text = Text::new("Влево", "Left");
pub const DOWN: Text = Text::new("Вниз", "Down");
pub const RIGHT: Text = Text::new("Вправо", "Right");
pub const QUICK_ATTACK: Text = Text::new("Быстрая атака", "Quick attack");
pub const MANUAL_AIM: Text = Text::new("Ручной прицел", "Manual aim");
pub const RESERVED_ACTION: Text = Text::new(
    "Эта кнопка зарезервирована или недопустима для действия",
    "This key is reserved or unavailable for this action",
);
pub const INVALID_LEGACY: Text = Text::new(
    "Несовместимая версия или пакет профиля",
    "Incompatible profile version or app",
);
pub const BAD_POINTS: Text = Text::new(
    "Недопустимые точки, радиусы или чувствительность",
    "Invalid positions, radii or sensitivity",
);
pub const STICK_BOUNDS: Text = Text::new(
    "Окружность стика выходит за пределы полотна",
    "The stick extends beyond the canvas",
);
pub const BAD_CHUNK: Text = Text::new("Недопустимая часть передачи", "Invalid transfer chunk");
pub const NO_RUNTIME_DIR: Text =
    Text::new("XDG_RUNTIME_DIR отсутствует", "XDG_RUNTIME_DIR is not set");
pub const NO_CONFIG_DIR: Text = Text::new(
    "Каталог настроек отсутствует",
    "Configuration directory is missing",
);
pub const PROFILE_TOO_LARGE: Text =
    Text::new("Файл профиля слишком большой", "Profile file is too large");
pub const BAD_PROFILE_PATH: Text = Text::new("Недопустимый путь профиля", "Invalid profile path");
pub const PARTIAL_MESSAGE: Text = Text::new("Незавершённое сообщение", "Incomplete message");
pub const MESSAGE_LIMIT: Text = Text::new("Сообщение превышает 64 КиБ", "Message exceeds 64 KiB");
pub const CHANNEL_CLOSED: Text = Text::new("Канал настроек закрыт", "Settings channel closed");
pub const BAD_REPLY: Text = Text::new(
    "Несовместимый ответ presenter",
    "Incompatible presenter response",
);
pub const PEER_UID: Text = Text::new("UID собеседника отличается", "Peer has a different user ID");
pub const SOCKET_DIR: Text = Text::new("Небезопасный каталог сокета", "Unsafe socket directory");
pub const SOCKET_BUSY: Text = Text::new(
    "Сокет presenter уже используется",
    "Presenter socket is already in use",
);
pub const QUEUE_BUSY: Text = Text::new("Очередь настроек занята", "Settings queue is busy");
pub const TIMEOUT: Text = Text::new("Presenter не ответил", "Presenter did not respond");
pub const BAD_CHANNEL: Text = Text::new(
    "Несовместимая версия канала настроек",
    "Incompatible settings protocol version",
);
pub const LANDSCAPE: Text = Text::new(
    "Полотно должно оставаться в альбомной ориентации",
    "Keep the canvas in landscape orientation",
);
pub const TAP_AIM: Text = Text::new("Тап / прицел", "Tap / aim");
pub const MOVEMENT: Text = Text::new("Движение", "Movement");
pub const TAP: Text = Text::new("Касание", "Tap");
pub const INVALID_PROFILE: Text =
    Text::new("Недопустимый профиль или пакет", "Invalid profile or app");
pub const INVALID_CANVAS: Text =
    Text::new("Недопустимое полотно профиля", "Invalid profile canvas");
pub const INVALID_GROUP: Text = Text::new(
    "Недопустимая или повторная группа",
    "Invalid or duplicate group",
);
pub const INVALID_ELEMENT: Text = Text::new(
    "Недопустимый или повторный элемент",
    "Invalid or duplicate control",
);
pub const MISSING_GROUP: Text =
    Text::new("Группа элемента отсутствует", "Control group is missing");
pub const BAD_KEY: Text = Text::new(
    "Зарезервированная или недопустимая кнопка",
    "Reserved or invalid key",
);
pub const DUPLICATE_KEY: Text = Text::new(
    "Физическая кнопка назначена дважды",
    "The same physical key is assigned twice",
);
pub const REMOVED: Text = Text::new("Элемент удалён", "The control was removed");
pub const BAD_BINDING: Text = Text::new("Недопустимое назначение", "Invalid binding");
pub const NO_CANVAS: Text = Text::new("Полотно недоступно", "Canvas unavailable");
pub const SUPER: Text = Text::new("Суперспособность", "Super");
pub const SUPER_AIM: Text = Text::new("Суперспособность с прицелом", "Aim Super");
pub const QUICK_SUPER: Text = Text::new("Быстрая суперспособность", "Quick Super");
pub const GADGET: Text = Text::new("Гаджет", "Gadget");
pub const HYPERCHARGE: Text = Text::new("Гиперзаряд", "Hypercharge");
pub const MAIN_ATTACK: Text = Text::new("Основная атака", "Main attack");
pub const STORE_VERSION: Text = Text::new(
    "Несовместимая версия хранилища Starr",
    "Incompatible Starr storage version",
);
pub const DUPLICATE_ID: Text = Text::new("Повторный ID профиля", "Duplicate profile ID");
pub const NO_ACTIVE_PROFILE: Text =
    Text::new("Активный профиль отсутствует", "Active profile is missing");
pub const LAYOUT_LIMIT: Text = Text::new("Файл раскладки превышает 4 МиБ", "Layout exceeds 4 MiB");
pub const LAYOUT_VERSION: Text = Text::new(
    "Несовместимая версия файла раскладки",
    "Incompatible layout file version",
);
pub const DATA_LIMIT: Text = Text::new(
    "Превышен допустимый размер данных Starr",
    "Starr data size limit exceeded",
);
pub const STORE_LIMIT: Text =
    Text::new("Хранилище превышает 4 МиБ", "Profile storage exceeds 4 MiB");
pub const STALE_STORE: Text = Text::new(
    "Хранилище изменилось. Перечитайте сохранённый профиль",
    "Profiles changed. Reload the saved profile",
);
pub const NO_STORE_DIR: Text = Text::new(
    "Отсутствует каталог хранилища",
    "Profile storage directory is missing",
);
pub const COPY_SELECTION: Text = Text::new(
    "Выберите элементы для копирования",
    "Select controls to copy",
);
pub const PASTE_BOUNDS: Text = Text::new(
    "Выделение не помещается на полотне",
    "The selection does not fit on the canvas",
);
pub const NOT_INSTALLED: Text = Text::new("DroidLoom не установлен", "DroidLoom is not installed");
pub const STOPPED: Text = Text::new("DroidLoom выключен", "DroidLoom is stopped");
pub const CATALOG_PENDING: Text = Text::new(
    "Каталог приложений DroidLoom пока недоступен",
    "The DroidLoom app list is not yet available",
);
pub const GAME_MISSING: Text = Text::new(
    "Brawl Stars не установлена в DroidLoom",
    "Brawl Stars is not installed in DroidLoom",
);
pub const GAME_AVAILABLE: Text = Text::new(
    "Brawl Stars доступна в DroidLoom",
    "Brawl Stars is available in DroidLoom",
);
pub const CONNECTION_FAILED: Text =
    Text::new("Ошибка связи с DroidLoom", "Could not connect to DroidLoom");
pub const BAD_RUNTIME: Text = Text::new(
    "Несовместимый ответ DroidLoom",
    "Incompatible DroidLoom response",
);
pub const LAUNCH_TIMEOUT: Text = Text::new(
    "DroidLoom не успел открыть игру",
    "Timed out waiting for DroidLoom to open the game",
);
pub const LAUNCH_FAILED: Text = Text::new(
    "DroidLoom не смог открыть игру",
    "DroidLoom could not open the game",
);
pub const INCOMPATIBLE: Text = Text::new(
    "Несовместимый presenter Starr",
    "Incompatible Starr presenter",
);
pub const OUTDATED: Text = Text::new(
    "Запущен presenter предыдущей версии",
    "An older Starr presenter is running",
);
pub const PAUSED: Text = Text::new("На паузе", "Paused");
pub const STOCK: Text = Text::new(
    "DroidLoom использует штатный presenter",
    "DroidLoom is using the standard presenter",
);
pub const WAITING: Text = Text::new(
    "Ожидание presenter Starr",
    "Waiting for the Starr presenter",
);
pub const UPDATE_HINT: Text = Text::new(
    "Для подключения редактора обновите пакет и перезапустите droidloom.service.",
    "Update Starr and restart droidloom.service to use the editor.",
);
pub const STOCK_HINT: Text = Text::new(
    "Для этой сборки DroidLoom требуется совместимый пакет Starr. Штатный ввод доступен.",
    "This version of DroidLoom needs a compatible Starr package. Standard input is available.",
);
pub const RESTART_HINT: Text = Text::new(
    "Если DroidLoom уже запущен, перезапустите пользовательский droidloom.service после обновления Starr.",
    "If DroidLoom is running, restart droidloom.service after updating Starr.",
);
pub const WINDOW_HINT: Text = Text::new(
    "Выберите окно игры. Ctrl+Shift+F9 открывает редактор, F8 переключает управление.",
    "Select the game window. Ctrl+Shift+F9 opens the editor. F8 toggles controls.",
);
pub const SHORTCUTS: Text = Text::new(
    "Откройте редактор кнопкой Starr или сочетанием Ctrl+Shift+F9 в окне игры. F8 переключает управление, Tab отменяет прицел.",
    "Click Starr in the game window or press Ctrl+Shift+F9 to open the editor. F8 toggles controls. Tab cancels aiming.",
);
pub const OPENING: Text = Text::new("Открываем игру…", "Opening game…");
pub const OPEN_GAME: Text = Text::new("Открыть игру", "Open game");
pub const PAUSE: Text = Text::new("Пауза", "Pause");
pub const ENABLE_CONTROLS: Text = Text::new("Включить управление", "Enable controls");
pub const DIAGNOSTICS_COPIED: Text = Text::new(
    "Локальная диагностика скопирована",
    "Local diagnostics copied",
);
pub const IMPORT_TITLE: Text = Text::new("Импорт раскладки Starr", "Import Starr layout");
pub const EXPORT_TITLE: Text = Text::new("Экспорт раскладки Starr", "Export Starr layout");
pub const EXPORT_FILENAME: Text = Text::new("Раскладка Starr.json", "Starr layout.json");
pub const LOCAL_ONLY: Text = Text::new("Выберите локальный файл", "Choose a local file");
pub const CHECK_RUNTIME: Text = Text::new("Проверяем DroidLoom…", "Checking DroidLoom…");
pub const CHECK_PRESENTER: Text =
    Text::new("Проверяем presenter Starr…", "Checking Starr presenter…");
pub const LAYOUTS: Text = Text::new("Локальные раскладки", "Local layouts");
pub const LAYOUT_LABEL: Text = Text::new("Раскладка Starr", "Starr layout");
pub const ACTIVATE: Text = Text::new("Выбрать", "Select");
pub const IMPORT: Text = Text::new("Импорт…", "Import…");
pub const EXPORT: Text = Text::new("Экспорт…", "Export…");
pub const EXPORT_DRAFT: Text = Text::new("Экспорт черновика…", "Export draft…");
pub const RESCAN: Text = Text::new("Проверить снова", "Check again");
pub const DIAGNOSTICS: Text = Text::new("Копировать диагностику", "Copy diagnostics");
pub const GO_TO_STARR: Text = Text::new(
    "Перейдите в окно игры и нажмите Starr",
    "Switch to the game window and click Starr",
);
pub const GO_TO_GAME: Text = Text::new("Перейдите в окно игры", "Switch to the game window");
pub const IMPORTED: Text = Text::new("Раскладка импортирована", "Layout imported");
pub const EXPORTED: Text = Text::new("Файл раскладки сохранён", "Layout file saved");
pub const FILE_SIZE: Text = Text::new(
    "Размер файла должен быть от 1 байта до 4 МиБ",
    "File size must be between 1 byte and 4 MiB",
);
pub const NO_TRANSFER_ID: Text = Text::new("ID передачи отсутствует", "Missing transfer ID");
pub const BAD_RESPONSE_SIZE: Text =
    Text::new("Недопустимый размер ответа", "Invalid response size");
pub const NO_HASH: Text = Text::new("SHA-256 отсутствует", "Missing SHA-256");
pub const WRONG_FILE: Text = Text::new(
    "Presenter подтвердил другой файл",
    "The presenter confirmed a different file",
);
pub const CHUNK_ORDER: Text = Text::new(
    "Нарушена последовательность частей",
    "File chunks arrived out of order",
);
pub const MISSING_CHUNK: Text = Text::new("Часть ответа отсутствует", "Missing response chunk");
pub const TRANSFER_CORRUPTED: Text = Text::new(
    "Файл повреждён при передаче",
    "File corrupted during transfer",
);
pub const BAD_PATH: Text = Text::new("Недопустимый путь файла", "Invalid file path");
pub const UI_LIMIT: Text = Text::new(
    "Настройки интерфейса слишком велики",
    "Interface settings are too large",
);
pub const MISSING_PROFILES_DIR: Text = Text::new(
    "Каталог профилей отсутствует",
    "Profile directory is missing",
);
pub const RMB: Text = Text::new("ПКМ", "RMB");
pub const MMB: Text = Text::new("СКМ", "MMB");
pub const SPACE: Text = Text::new("Пробел", "Space");
pub const INPUT_LOST: Text = Text::new(
    "Канал ввода прерван. Включите управление снова",
    "Input disconnected. Enable controls again",
);
pub const EDITOR_CHANGED: Text = Text::new(
    "Окно редактора изменилось. Откройте Starr снова",
    "The editor window changed. Reopen Starr",
);
pub const BOUNDS_CHANGED: Text = Text::new(
    "Полотно изменилось. Проверьте его границы",
    "Canvas changed. Check its boundaries",
);
pub const ROUTE_CHANGED: Text = Text::new(
    "Окно или канал изменились. Включите управление снова",
    "Window or input channel changed. Enable controls again",
);
pub const CANVAS_CHANGED: Text = Text::new(
    "Полотно изменилось. Проверьте и включите управление снова",
    "Canvas changed. Check it and enable controls again",
);
pub const TEXT_INPUT: Text = Text::new(
    "Текстовый ввод. Включите управление после редактирования",
    "Text input is active. Enable controls after editing",
);
pub const CHECK_GEOMETRY: Text = Text::new(
    "Проверьте геометрию и калибровку",
    "Check the canvas and calibration",
);
pub const CONTROLS_ON: Text = Text::new("Управление включено", "Controls enabled");
pub const INPUT_PAUSED: Text = Text::new(
    "Ввод приостановлен. Вернитесь в окно игры",
    "Input paused. Return to the game window",
);
pub const RETURN_AFTER_CHECK: Text = Text::new(
    "Проверьте профиль и калибровку, затем вернитесь в игру",
    "Check the profile and calibration, then return to the game",
);
pub const CHECK_PROFILE: Text = Text::new(
    "Проверьте профиль и калибровку",
    "Check the profile and calibration",
);
pub const FOCUS_STARR: Text = Text::new(
    "Перейдите в нужное окно и нажмите Starr",
    "Switch to the target window and click Starr",
);
pub const FINISH_INPUT: Text = Text::new(
    "Завершите ввод и дождитесь готовности полотна",
    "Finish typing and wait for the canvas",
);
pub const EDITING: Text = Text::new(
    "Редактирование. Управление на паузе",
    "Editing layout. Controls paused",
);
pub const WAIT_LANDSCAPE: Text = Text::new(
    "Дождитесь альбомного полотна с убранными панелями Android",
    "Wait for landscape mode with Android bars hidden",
);
pub const UI_BUSY: Text = Text::new(
    "Настройки интерфейса уже сохраняются",
    "Interface settings are already being saved",
);
pub const NO_SETTINGS_DIR: Text = Text::new(
    "Каталог настроек Starr недоступен",
    "Starr settings directory unavailable",
);
pub const NO_SOCKET: Text = Text::new("Сокет Starr недоступен", "Starr socket unavailable");
pub const RELOADED: Text = Text::new("Сохранённая раскладка перечитана", "Saved layout reloaded");
pub const WAIT_CANVAS: Text = Text::new(
    "Дождитесь готовности полотна",
    "Wait for the canvas to be ready",
);
pub const NO_PANEL: Text = Text::new("Панель Starr недоступна", "Starr panel unavailable");
pub const CHECK_FILE: Text = Text::new(
    "Проверьте файл профилей Starr",
    "Check the Starr profiles file",
);
pub const RESTARTED: Text = Text::new(
    "Presenter перезапущен. Обновите состояние",
    "Presenter restarted. Refresh the status",
);
pub const REVISION_CHANGED: Text = Text::new(
    "Ревизия изменилась. Перечитайте профиль",
    "The profile changed. Reload it",
);
pub const WAIT_WRITE: Text = Text::new(
    "Дождитесь текущей записи",
    "Wait for the current save to finish",
);
pub const REVISION_LIMIT: Text = Text::new(
    "Исчерпан диапазон ревизий",
    "Profile revision limit reached",
);
pub const NO_PROFILES_DIR: Text = Text::new(
    "Каталог профилей недоступен",
    "Profile directory unavailable",
);
pub const NO_CONTROL_CHANNEL: Text =
    Text::new("Канал управления недоступен", "Control channel unavailable");
pub const SAVING_PAUSED: Text = Text::new(
    "Запись профиля. Управление на паузе",
    "Saving profile. Controls paused",
);
pub const SAVE_ERROR: Text = Text::new(
    "Ошибка записи. Управление на паузе",
    "Save failed. Controls paused",
);
pub const BADGE_SHOWN: Text = Text::new(
    "Кнопка Starr будет видна в игре",
    "The Starr button will appear in the game",
);
pub const BADGE_HIDDEN: Text = Text::new(
    "Кнопка скрыта. Открыть редактор — Ctrl+Shift+F9",
    "Button hidden. Press Ctrl+Shift+F9 to open the editor",
);
pub const FPS_SAVED: Text = Text::new("Настройки FPS сохранены", "FPS settings saved");
pub const HINTS_ON: Text = Text::new(
    "Подсказки появятся после включения управления клавишей F8",
    "Press F8 to enable controls and show key hints",
);
pub const HINTS_OFF: Text = Text::new("Подсказки управления скрыты", "Key hints hidden");
pub const CLOSE_OR_SELECT: Text = Text::new(
    "Закройте редактор или выберите раскладку в панели",
    "Close the editor or select a layout in its panel",
);
pub const MISSING_LAYOUT: Text = Text::new("Раскладка отсутствует", "Layout not found");
pub const TRANSFER_INCOMPLETE: Text = Text::new("Передача не завершена", "Transfer is incomplete");
pub const CLOSE_TO_IMPORT: Text = Text::new(
    "Сохраните или закройте редактор перед импортом",
    "Save or close the editor before importing",
);
pub const CHECKSUM_CHANGED: Text = Text::new(
    "Контрольная сумма файла изменилась",
    "File checksum changed",
);
pub const LAYOUT_CHANGED: Text =
    Text::new("Активная раскладка изменилась", "Active layout changed");
pub const FINISH_TRANSFER: Text = Text::new(
    "Сначала завершите текущую передачу",
    "Finish the current transfer first",
);
pub const BAD_HASH_SIZE: Text =
    Text::new("Недопустимый размер или SHA-256", "Invalid size or SHA-256");
pub const UNEXPECTED_CHUNK: Text =
    Text::new("Неожиданная часть передачи", "Unexpected transfer chunk");
pub const ONE_WINDOW: Text = Text::new(
    "Оставьте одно целевое окно или включите управление в нём клавишей F8",
    "Keep one game window open or press F8 in the target window",
);
pub const FOCUS_PROBE: Text = Text::new(
    "Фокус тестового окна обязателен",
    "Focus the test window first",
);
pub const EDIT_V2: Text = Text::new(
    "Откройте Starr в окне игры для редактирования профиля v2",
    "Open Starr in the game window to edit a v2 profile",
);
pub const DRAFT_CLOSED: Text = Text::new("Черновик закрыт", "Draft closed");
pub const TRANSFER_EXPIRED: Text = Text::new(
    "Передача завершена или просрочена",
    "Transfer finished or expired",
);
pub const BAD_BUFFER: Text = Text::new("Недопустимый буфер редактора", "Invalid editor buffer");
pub const CONTROLS_PAUSED: Text = Text::new("Управление на паузе", "Controls paused");
pub const OPEN_EDITOR: Text = Text::new("Открыть редактор Starr", "Open Starr editor");
pub const EDITOR_TITLE: Text = Text::new("Starr · редактор управления", "Starr · control editor");
pub const REVIEW_BOUNDS: Text = Text::new(
    "Проверьте границы игрового полотна. Ввод останется на паузе до калибровки.",
    "Check the canvas boundaries. Input will stay paused until calibration.",
);
pub const NO_ENABLED: Text = Text::new(
    "В выбранной раскладке нет включённых элементов.",
    "No controls are enabled in this layout.",
);
pub const PRESS_KEY_HINT: Text = Text::new(
    "Нажмите кнопку. Esc отменяет назначение",
    "Press a key. Esc cancels the assignment",
);
pub const TOP_LEFT_PROMPT: Text = Text::new(
    "Укажите верхний левый угол игровой области",
    "Click the top left corner of the game area",
);
pub const UNDONE: Text = Text::new("Последнее изменение отменено", "Last change undone");
pub const CANVAS_CONFIRMED: Text = Text::new("Полотно подтверждено", "Canvas confirmed");
pub const RESERVED: Text = Text::new(
    "Кнопка зарезервирована. Выберите другую или нажмите Esc",
    "This key is reserved. Choose another or press Esc",
);
pub const ASSIGNED: Text = Text::new("Назначение сохранено в черновике", "Binding saved to draft");
pub const HEX_INPUT: Text = Text::new(
    "Введите шесть знаков HEX, например #2277CC",
    "Enter six hex digits, for example #2277CC",
);
pub const BAD_NAME: Text = Text::new("Укажите допустимое имя", "Enter a valid name");
pub const COPY_FIRST: Text = Text::new(
    "Скопируйте элементы Starr",
    "Copy some Starr controls first",
);
pub const PLACE_CONTROL: Text = Text::new(
    "Укажите положение на игровом полотне",
    "Click a position on the game canvas",
);
pub const PICK_CENTER: Text = Text::new(
    "Кликните по центру персонажа на игровом полотне. Esc отменяет",
    "Click the character’s center on the canvas. Esc cancels",
);
pub const ALREADY_SMART: Text = Text::new(
    "Элементы Smart уже есть в раскладке. Для исходных клавиш выберите «Создать Smart».",
    "This layout already has Smart controls. Choose “Create Smart” for the original bindings.",
);
pub const SMART_ADDED: Text = Text::new(
    "Элементы Smart добавлены. Проверьте их положение перед сохранением.",
    "Smart controls added. Check their positions before saving.",
);
pub const NEW_LAYOUT: Text = Text::new("Новая раскладка", "New layout");
pub const SELECT_TAP: Text = Text::new(
    "Выберите касание или комбинированное действие",
    "Select a tap or tap / aim control",
);
pub const ASSIGN_ALL: Text = Text::new("Назначьте все кнопки", "Assign all keys");
pub const SELECT_ELEMENT: Text = Text::new("Выберите элемент", "Select a control");
pub const BOTTOM_RIGHT_PROMPT: Text = Text::new(
    "Укажите нижний правый угол игровой области",
    "Click the bottom right corner of the game area",
);
pub const SELECT_AIM: Text = Text::new("Выберите прицельное действие", "Select an aim control");
pub const ORIGIN_SET: Text = Text::new("Точка отсчёта установлена", "Aim origin set");
pub const PROFILES: Text = Text::new("Раскладки", "Layouts");
pub const SAVE: Text = Text::new("Сохранить", "Save");
pub const CANCEL: Text = Text::new("Отмена", "Cancel");
pub const HIDE_BADGE: Text = Text::new("Скрыть кнопку Starr", "Hide Starr button");
pub const SHOW_BADGE: Text = Text::new("Показать кнопку Starr", "Show Starr button");
pub const HIDE_HINTS: Text = Text::new("Скрыть управление в игре", "Hide key hints in game");
pub const SHOW_HINTS: Text = Text::new("Показывать управление в игре", "Show key hints in game");
pub const HIDE_PANEL: Text = Text::new("Скрыть панель", "Hide panel");
pub const ELEMENTS: Text = Text::new("Элементы", "Controls");
pub const FULL_CANVAS: Text = Text::new("Всё полотно", "Full canvas");
pub const BACK: Text = Text::new("Назад", "Back");
pub const CHECK_CANVAS: Text = Text::new("Проверить полотно", "Check canvas");
pub const PANEL_RIGHT: Text = Text::new("Панель вправо", "Panel on right");
pub const PANEL_LEFT: Text = Text::new("Панель влево", "Panel on left");
pub const RELOAD_PROFILE: Text = Text::new("Перечитать профиль", "Reload profile");
pub const SAVING_PROFILE: Text = Text::new("Запись профиля…", "Saving profile…");
pub const CONFIRM_BOUNDS: Text = Text::new(
    "Подтвердите границы игрового полотна перед включением управления",
    "Confirm the game area before enabling controls",
);
pub const NAVIGATION: Text = Text::new(
    "Управление на паузе · Ctrl+колесо меняет масштаб · СКМ перемещает полотно",
    "Controls paused · Ctrl+wheel to zoom · Middle mouse button to pan",
);
pub const REVIEW_LAYOUT: Text = Text::new("Проверка раскладки", "Review layout");
pub const ASSIGN_KEY: Text = Text::new("Назначить кнопку", "Assign key");
pub const TO_EDITOR: Text = Text::new("К редактору", "Back to editor");
pub const SAVE_ANYWAY: Text = Text::new("Сохранить всё равно", "Save anyway");
pub const DISCARD: Text = Text::new("Закрыть без сохранения?", "Close without saving?");
pub const RELOAD: Text = Text::new("Перечитать", "Reload");
pub const CLOSE: Text = Text::new("Закрыть", "Close");
pub const CONTINUE: Text = Text::new("Продолжить", "Continue");
pub const MOVE_BINDING: Text = Text::new("Перенести назначение?", "Move this binding?");
pub const PRESS_KEY: Text = Text::new("Нажмите кнопку", "Press a key");
pub const UNDO: Text = Text::new("Отменить", "Undo");
pub const MOVE: Text = Text::new("Перенести", "Move");
pub const FPS_LIMIT: Text = Text::new("Лимит FPS", "FPS limit");
pub const FPS_AUTO: Text = Text::new("По частоте экрана", "Match display");
pub const FPS_BOTH: Text = Text::new("Приложение / экран", "App / display");
pub const FPS_APP: Text = Text::new("Приложение · 120 FPS", "App · 120 FPS");
pub const FPS_DISPLAY: Text = Text::new("Экран · 60 FPS", "Display · 60 FPS");
pub const FPS_NUMBER: Text = Text::new("Только число · 120", "Number only · 120");
pub const FPS_HIDE: Text = Text::new("Скрыть", "Hidden");
pub const FPS_HINT: Text = Text::new(
    "Лимит задаёт частоту для Android. Если FPS не вырос, перезапустите приложение. Частота монитора не меняется.",
    "The limit sets the Android refresh rate. If FPS stays low, restart the app. Your monitor keeps its own refresh rate.",
);
pub const FPS_COUNTER: Text = Text::new("Счётчик FPS", "FPS counter");
pub const SHOW_FPS: Text = Text::new("Показывать FPS", "Show FPS");
pub const TRANSPARENT: Text = Text::new("Прозрачный фон", "Transparent background");
pub const TOP_LEFT: Text = Text::new("Верхний левый", "Top left");
pub const TOP_RIGHT: Text = Text::new("Верхний правый", "Top right");
pub const BOTTOM_LEFT: Text = Text::new("Нижний левый", "Bottom left");
pub const BOTTOM_RIGHT: Text = Text::new("Нижний правый", "Bottom right");
pub const APPLY: Text = Text::new("Применить", "Apply");
pub const SAVING_SETTINGS: Text = Text::new("Запись настроек…", "Saving settings…");
pub const ENTER_HINT: Text = Text::new(
    "Enter применить · Esc отменить ввод",
    "Enter to apply · Esc to cancel",
);
pub const HEX_HINT: Text = Text::new(
    "Цвет фона задаётся в HEX",
    "Use a hex value for the background color",
);
pub const CREATE_LAYOUT: Text = Text::new("Создать раскладку", "Create layout");
pub const CREATE_SMART: Text = Text::new("Создать Smart", "Create Smart");
pub const RENAME: Text = Text::new("Переименовать", "Rename");
pub const ADD_STICK: Text = Text::new("+ Стик", "+ Stick");
pub const ADD_TAP: Text = Text::new("+ Тап", "+ Tap");
pub const ADD_AIM: Text = Text::new("+ Прицел", "+ Aim");
pub const ADD_TAP_AIM: Text = Text::new("+ Тап / прицел", "+ Tap / aim");
pub const ADD_SMART: Text = Text::new("Добавить из Smart", "Add from Smart");
pub const COPY: Text = Text::new("Копия", "Copy");
pub const PASTE: Text = Text::new("Вставить", "Paste");
pub const SEARCH: Text = Text::new("Поиск элементов", "Search controls");
pub const ENABLED: Text = Text::new("Включено", "Enabled");
pub const ENABLE: Text = Text::new("Включить", "Enable");
pub const DELETE: Text = Text::new("Удалить", "Delete");
pub const NO_GROUP: Text = Text::new("Без группы", "No group");
pub const ADD_GROUP: Text = Text::new("+ Группа", "+ Group");
pub const ADD_AIM_TO_TAP: Text = Text::new("Добавить прицел к касанию", "Add aim to tap");
pub const TAP_PULSE: Text = Text::new("Режим · Одиночный тап", "Mode · Single tap");
pub const TAP_HELD: Text = Text::new("Режим · До отпускания", "Mode · Until release");
pub const TAP_ONLY: Text = Text::new("Оставить только касание", "Keep tap only");
pub const RADIUS: Text = Text::new("Радиус", "Radius");
pub const PICK_ORIGIN: Text = Text::new("Указать точку отсчёта", "Set aim origin");
pub const ORIGIN_X: Text = Text::new("Отсчёт X", "Origin X");
pub const ORIGIN_Y: Text = Text::new("Отсчёт Y", "Origin Y");
pub const SENSITIVITY: Text = Text::new("Чувств.", "Sensitivity");
pub const HOLD_MS: Text = Text::new("Удержание, мс", "Hold, ms");
pub const ASSIGN: Text = Text::new("Назначить", "Assign");
pub const HOLD_RANGE: Text = Text::new(
    "Укажите целое число от 60 до 450 мс",
    "Enter a whole number from 60 to 450 ms",
);
pub const NUMBER: Text = Text::new("Введите число", "Enter a number");
pub const NO_FIELD: Text = Text::new("Поле недоступно", "Field unavailable");
pub const LANGUAGE: Text = Text::new("Язык", "Language");
pub const AUTOMATIC: Text = Text::new("Автоматически", "Automatic");
pub const SAVE_LANGUAGE: Text = Text::new("Не удалось сохранить язык", "Could not save language");
pub const COPY_HINT: Text = Text::new(
    "Встроенная раскладка · Изменения сохранятся в отдельной копии",
    "Built-in layout · Changes will be saved as a separate copy",
);
pub const PARSE_LAYOUT: Text = Text::new(
    "Не удалось прочитать файл раскладки",
    "Could not read the layout file",
);
pub const PARSE_STORE: Text = Text::new(
    "Не удалось прочитать хранилище раскладок",
    "Could not read layout storage",
);
pub const APPLICATIONS: Text = Text::new("Мои приложения", "My apps");
pub const ADD_APP: Text = Text::new("Добавить приложение…", "Add app…");
pub const REMOVE_APP: Text = Text::new("Убрать из Starr", "Remove from Starr");
pub const INSTALLED: Text = Text::new("Установлено в DroidLoom", "Installed in DroidLoom");
pub const ADD: Text = Text::new("Добавить", "Add");
pub const APP_ADDED: Text = Text::new(
    "Приложение добавлено. Настройте кнопки через Ctrl+Shift+F9.",
    "App added. Press Ctrl+Shift+F9 to customize controls.",
);
pub const APP_REMOVED: Text = Text::new(
    "Приложение убрано из Starr. Его раскладки сохранены.",
    "App removed from Starr. Its layouts have been kept.",
);
pub const NO_APPS: Text = Text::new(
    "Все приложения из каталога уже добавлены",
    "All apps in the catalog have been added",
);
pub const INVALID_APP: Text = Text::new(
    "Проверьте приложение и обновите список",
    "Check the app and refresh the list",
);
pub const PINNED: Text = Text::new(
    "Brawl Stars всегда доступна в Starr",
    "Brawl Stars is always available in Starr",
);
pub const APP_AVAILABLE: Text = Text::new(
    "Приложение доступно в DroidLoom",
    "App available in DroidLoom",
);
pub const APP_MISSING: Text = Text::new(
    "Приложение отсутствует в DroidLoom",
    "App not found in DroidLoom",
);
pub const OPEN_APP: Text = Text::new("Открыть приложение", "Open app");
pub const APP_OPENING: Text = Text::new("Открываем приложение…", "Opening app…");
pub const APP_LAUNCH_ERROR: Text = Text::new(
    "DroidLoom не смог открыть приложение",
    "DroidLoom could not open the app",
);
pub const APP_SHORTCUTS: Text = Text::new(
    "В окне приложения нажмите Ctrl+Shift+F9 для настройки кнопок. F8 переключает управление, Tab отменяет прицел.",
    "In the app window, press Ctrl+Shift+F9 to edit bindings. F8 toggles controls. Tab cancels aiming.",
);
pub const APP_GO: Text = Text::new("Перейдите в окно приложения", "Switch to the app window");
pub const APP_BUSY: Text = Text::new(
    "Завершите редактирование и дождитесь сохранения",
    "Finish editing and wait for the save to complete",
);
pub const APP_LAYOUT: Text = Text::new("Основная", "Default");
pub const APP_TAP: Text = Text::new("Быстрое касание", "Quick tap");
pub const APP_CANVAS: Text = Text::new(
    "Дождитесь готовности окна и закройте экранную клавиатуру",
    "Wait for the window and close the on-screen keyboard",
);
pub const WRONG_APP: Text = Text::new(
    "Эта раскладка относится к другому приложению",
    "This layout belongs to another app",
);
pub const NO_MATCHES: Text = Text::new("Ничего не найдено", "No matches");
pub const SEARCH_APPS: Text = Text::new("Название или имя пакета", "App name or package ID");
pub const REMOVE_HINT: Text = Text::new(
    "Отключить управление и сохранить раскладки. Приложение останется в DroidLoom.",
    "Disable mapping and keep layouts. The app will stay installed in DroidLoom.",
);

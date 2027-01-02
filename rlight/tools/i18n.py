# Усі тексти інтерфейсу. Запуск: python3 tools/i18n.py (генерує src/i18n.rs).
# Порядок колонок: en uk de es fr ja ko pt ru zh_cn zh_tw
LANGS = [("En","English"),("Uk","Українська"),("De","Deutsch"),("Es","Español"),("Fr","Français"),("Ja","日本語"),("Ko","한국어"),("Pt","Português (Brasil)"),("Ru","Русский"),("ZhCn","简体中文"),("ZhTw","繁體中文")]
T = """
Lighting|LIGHTING|ПІДСВІТКА|BELEUCHTUNG|ILUMINACIÓN|ÉCLAIRAGE|ライティング|조명|ILUMINAÇÃO|ПОДСВЕТКА|灯光|燈光
Profiles|PROFILES|ПРОФІЛІ|PROFILE|PERFILES|PROFILS|プロファイル|프로필|PERFIS|ПРОФИЛИ|配置文件|設定檔
Settings|SETTINGS|НАЛАШТУВАННЯ|EINSTELLUNGEN|AJUSTES|PARAMÈTRES|設定|설정|CONFIGURAÇÕES|НАСТРОЙКИ|设置|設定
Devices|DEVICES|ПРИСТРОЇ|GERÄTE|DISPOSITIVOS|APPAREILS|デバイス|장치|DISPOSITIVOS|УСТРОЙСТВА|设备|裝置
AllTogether|All together|Усі разом|Alle zusammen|Todos juntos|Tous ensemble|すべて同期|모두 함께|Todos juntos|Все вместе|全部同步|全部同步
AllDevices|All devices|Усі пристрої|Alle Geräte|Todos los dispositivos|Tous les appareils|すべてのデバイス|모든 장치|Todos os dispositivos|Все устройства|所有设备|所有裝置
Connected|connected|підключено|verbunden|conectados|connectés|接続中|연결됨|conectados|подключено|已连接|已連接
NoDevices|No Razer devices found|Пристроїв Razer не знайдено|Keine Razer-Geräte gefunden|No se encontraron dispositivos Razer|Aucun appareil Razer trouvé|Razer デバイスが見つかりません|Razer 장치가 없습니다|Nenhum dispositivo Razer encontrado|Устройства Razer не найдены|未找到 Razer 设备|找不到 Razer 裝置
Keyboard|Keyboard|Клавіатура|Tastatur|Teclado|Clavier|キーボード|키보드|Teclado|Клавиатура|键盘|鍵盤
Mouse|Mouse|Мишка|Maus|Ratón|Souris|マウス|마우스|Mouse|Мышь|鼠标|滑鼠
Headset|Headset|Навушники|Headset|Auriculares|Casque|ヘッドセット|헤드셋|Headset|Гарнитура|耳机|耳機
Accessory|Accessory|Аксесуар|Zubehör|Accesorio|Accessoire|アクセサリ|액세서리|Acessório|Аксессуар|配件|配件
Unknown|Unknown device|Невідомий пристрій|Unbekanntes Gerät|Dispositivo desconocido|Appareil inconnu|不明なデバイス|알 수 없는 장치|Dispositivo desconhecido|Неизвестное устройство|未知设备|未知裝置
NoControl|no control|без керування|nicht steuerbar|sin control|non contrôlable|制御不可|제어 불가|sem controle|без управления|不可控制|無法控制
Effect|EFFECT|ЕФЕКТ|EFFEKT|EFECTO|EFFET|エフェクト|효과|EFEITO|ЭФФЕКТ|效果|效果
Parameters|PARAMETERS|ПАРАМЕТРИ|PARAMETER|PARÁMETROS|RÉGLAGES|パラメータ|매개변수|PARÂMETROS|ПАРАМЕТРЫ|参数|參數
Static|Static|Статичний|Statisch|Estático|Statique|スタティック|고정|Estático|Статичный|静态|恆亮
Breathing|Breathing|Дихання|Atmung|Respiración|Respiration|ブリージング|숨쉬기|Respiração|Дыхание|呼吸|呼吸
Spectrum|Spectrum|Спектр|Spektrum|Espectro|Spectre|スペクトラム|스펙트럼|Espectro|Спектр|光谱循环|光譜循環
Wave|Wave|Хвиля|Welle|Ola|Vague|ウェーブ|웨이브|Onda|Волна|波浪|波浪
Reactive|Reactive|Реакція на клік|Reaktiv|Reactivo|Réactif|リアクティブ|반응형|Reativo|Реакция на клик|响应|回應
Starlight|Starlight|Зоряне світло|Sternenlicht|Luz estelar|Lumière d'étoiles|スターライト|별빛|Luz estelar|Звёздный свет|星光|星光
Gradient|Gradient|Градієнт|Farbverlauf|Degradado|Dégradé|グラデーション|그라데이션|Gradiente|Градиент|渐变|漸層
Fire|Fire|Вогонь|Feuer|Fuego|Feu|ファイア|불꽃|Fogo|Огонь|火焰|火焰
Zones|Zones|Зони|Zonen|Zonas|Zones|ゾーン|구역|Zonas|Зоны|分区|分區
Off|Off|Вимкнено|Aus|Apagado|Éteint|オフ|끄기|Desligado|Выключено|关闭|關閉
Color|Color|Колір|Farbe|Color|Couleur|色|색상|Cor|Цвет|颜色|顏色
Color2|Second color|Другий колір|Zweite Farbe|Segundo color|Deuxième couleur|2 色目|두 번째 색상|Segunda cor|Второй цвет|第二颜色|第二顏色
Zone|Zone|Зона|Zone|Zona|Zone|ゾーン|구역|Zona|Зона|分区|分區
ColorAllZones|Apply color to all zones|Цей колір на всі зони|Farbe auf alle Zonen|Aplicar a todas las zonas|Appliquer à toutes les zones|全ゾーンに適用|모든 구역에 적용|Aplicar a todas as zonas|Этот цвет на все зоны|应用到所有分区|套用到所有分區
Speed|Speed|Швидкість|Geschwindigkeit|Velocidad|Vitesse|速度|속도|Velocidade|Скорость|速度|速度
Reverse|Reverse direction|У зворотний бік|Richtung umkehren|Invertir dirección|Inverser le sens|逆方向|반대 방향|Inverter direção|В обратную сторону|反向|反向
Brightness|Brightness, %|Яскравість, %|Helligkeit, %|Brillo, %|Luminosité, %|明るさ, %|밝기, %|Brilho, %|Яркость, %|亮度, %|亮度, %
ProfilesHint|A profile stores the effect of the current selection.|Профіль зберігає ефект того, що зараз обрано ліворуч.|Ein Profil speichert den Effekt der aktuellen Auswahl.|Un perfil guarda el efecto de la selección actual.|Un profil enregistre l'effet de la sélection actuelle.|プロファイルは現在の選択のエフェクトを保存します。|프로필은 현재 선택한 항목의 효과를 저장합니다.|Um perfil salva o efeito da seleção atual.|Профиль сохраняет эффект текущего выбора.|配置文件保存当前所选项的效果。|設定檔會儲存目前所選項目的效果。
Name|Name|Назва|Name|Nombre|Nom|名前|이름|Nome|Название|名称|名稱
SaveProfile|Save profile|Зберегти профіль|Profil speichern|Guardar perfil|Enregistrer le profil|プロファイルを保存|프로필 저장|Salvar perfil|Сохранить профиль|保存配置文件|儲存設定檔
System|SYSTEM|СИСТЕМА|SYSTEM|SISTEMA|SYSTÈME|システム|시스템|SISTEMA|СИСТЕМА|系统|系統
Autostart|Start with Windows (in the tray)|Запускати разом із Windows (одразу в трей)|Mit Windows starten (im Infobereich)|Iniciar con Windows (en la bandeja)|Lancer avec Windows (dans la zone de notification)|Windows 起動時に開始（トレイ）|Windows 시작 시 실행(트레이)|Iniciar com o Windows (na bandeja)|Запускать вместе с Windows (в трее)|开机启动（最小化到托盘）|開機啟動（縮小到系統匣）
CloseHint|Closing the window hides it in the tray. Quit restores the stock lighting.|Хрестик ховає вікно в трей. «Вийти» повертає стокову підсвітку.|Schließen blendet in den Infobereich aus. Beenden stellt die Standardbeleuchtung wieder her.|Cerrar oculta la ventana en la bandeja. Salir restaura la iluminación original.|Fermer masque la fenêtre. Quitter rétablit l'éclairage d'origine.|閉じるとトレイに格納されます。終了すると標準のライティングに戻ります。|창을 닫으면 트레이로 숨겨집니다. 종료하면 기본 조명으로 돌아갑니다.|Fechar oculta a janela na bandeja. Sair restaura a iluminação original.|Крестик прячет окно в трей. «Выход» возвращает стандартную подсветку.|关闭窗口会隐藏到托盘。退出后恢复默认灯光。|關閉視窗會縮到系統匣。結束後恢復預設燈光。
Language|Language|Мова|Sprache|Idioma|Langue|言語|언어|Idioma|Язык|语言|語言
Open|Open|Відкрити|Öffnen|Abrir|Ouvrir|開く|열기|Abrir|Открыть|打开|開啟
Quit|Quit|Вийти|Beenden|Salir|Quitter|終了|종료|Sair|Выход|退出|結束
Applied|Applied|Застосовано|Angewendet|Aplicado|Appliqué|適用しました|적용됨|Aplicado|Применено|已应用|已套用
Unsupported|Lighting control is not supported yet|Керування підсвіткою ще не підтримується|Beleuchtungssteuerung noch nicht unterstützt|Control de iluminación aún no compatible|Éclairage pas encore pris en charge|ライティング制御は未対応です|조명 제어는 아직 지원되지 않습니다|Controle de iluminação ainda não suportado|Управление подсветкой пока не поддерживается|暂不支持灯光控制|尚不支援燈光控制
Asleep|Device is not responding (asleep?)|Пристрій не відповідає (спить?)|Gerät antwortet nicht (Ruhemodus?)|El dispositivo no responde (¿en reposo?)|L'appareil ne répond pas (en veille ?)|デバイスが応答しません（スリープ中？）|장치가 응답하지 않습니다(절전?)|O dispositivo não responde (em repouso?)|Устройство не отвечает (спит?)|设备无响应（休眠？）|裝置沒有回應（休眠？）
EffectUnsupported|This device does not support the effect|Пристрій не підтримує цей ефект|Das Gerät unterstützt diesen Effekt nicht|El dispositivo no admite este efecto|L'appareil ne prend pas en charge cet effet|このエフェクトは非対応です|장치가 이 효과를 지원하지 않습니다|O dispositivo não suporta este efeito|Устройство не поддерживает этот эффект|设备不支持此效果|裝置不支援此效果
Failed|Communication error|Помилка зв'язку|Kommunikationsfehler|Error de comunicación|Erreur de communication|通信エラー|통신 오류|Erro de comunicação|Ошибка связи|通信错误|通訊錯誤
SaveFailed|Could not save settings|Не вдалося зберегти налаштування|Einstellungen konnten nicht gespeichert werden|No se pudieron guardar los ajustes|Impossible d'enregistrer les paramètres|設定を保存できません|설정을 저장할 수 없습니다|Não foi possível salvar|Не удалось сохранить настройки|无法保存设置|無法儲存設定
AutostartError|Autostart error|Помилка автозапуску|Autostart-Fehler|Error de inicio automático|Erreur de démarrage automatique|自動起動エラー|자동 실행 오류|Erro de inicialização|Ошибка автозапуска|开机启动错误|開機啟動錯誤
NoLighting|This device has no controllable lighting|У пристрою немає керованої підсвітки|Keine steuerbare Beleuchtung|Sin iluminación controlable|Aucun éclairage contrôlable|制御できるライティングがありません|제어 가능한 조명이 없습니다|Sem iluminação controlável|Нет управляемой подсветки|该设备没有可控灯光|此裝置沒有可控燈光
Autodetected|Applied (experimental support)|Застосовано (експериментальна підтримка)|Angewendet (experimentell)|Aplicado (compatibilidad experimental)|Appliqué (prise en charge expérimentale)|適用しました（試験的対応）|적용됨(실험적 지원)|Aplicado (suporte experimental)|Применено (экспериментально)|已应用（实验性支持）|已套用（實驗性支援）
LowBattery|Low battery|Низький заряд|Akku schwach|Batería baja|Batterie faible|バッテリー残量低下|배터리 부족|Bateria fraca|Низкий заряд|电量低|電量不足
Games|GAME PROFILES|ПРОФІЛІ ІГОР|SPIELPROFILE|PERFILES DE JUEGOS|PROFILS DE JEUX|ゲームプロファイル|게임 프로필|PERFIS DE JOGOS|ПРОФИЛИ ИГР|游戏配置|遊戲設定檔
GamesHint|The profile applies to all devices while the program is running.|Поки програма запущена, профіль діє на всі пристрої.|Das Profil gilt für alle Geräte, solange das Programm läuft.|El perfil se aplica a todo mientras el programa está abierto.|Le profil s'applique à tous tant que le programme est ouvert.|プログラム実行中は全デバイスに適用されます。|프로그램 실행 중에는 모든 장치에 적용됩니다.|O perfil vale para todos enquanto o programa estiver aberto.|Пока программа запущена, профиль действует на все устройства.|程序运行时，配置应用于所有设备。|程式執行時，設定檔套用到所有裝置。
Running|Running programs|Запущені програми|Laufende Programme|Programas abiertos|Programmes ouverts|実行中のプログラム|실행 중인 프로그램|Programas abertos|Запущенные программы|正在运行的程序|執行中的程式
Add|Add|Додати|Hinzufügen|Añadir|Ajouter|追加|추가|Adicionar|Добавить|添加|新增
ResetOnShutdown|Restore stock lighting when the PC shuts down|Повертати стокову підсвітку при вимкненні ПК|Beim Herunterfahren Standardbeleuchtung wiederherstellen|Restaurar la iluminación original al apagar|Rétablir l'éclairage d'origine à l'extinction|シャットダウン時に標準のライティングに戻す|PC 종료 시 기본 조명으로 복원|Restaurar a iluminação original ao desligar|Возвращать стандартную подсветку при выключении|关机时恢复默认灯光|關機時恢復預設燈光
Updates|UPDATES|ОНОВЛЕННЯ|UPDATES|ACTUALIZACIONES|MISES À JOUR|アップデート|업데이트|ATUALIZAÇÕES|ОБНОВЛЕНИЯ|更新|更新
CheckOnStart|Check on startup|Перевіряти під час запуску|Beim Start prüfen|Buscar al iniciar|Vérifier au démarrage|起動時に確認|시작할 때 확인|Verificar ao iniciar|Проверять при запуске|启动时检查|啟動時檢查
CheckNow|Check now|Перевірити зараз|Jetzt prüfen|Buscar ahora|Vérifier|今すぐ確認|지금 확인|Verificar agora|Проверить сейчас|立即检查|立即檢查
Latest|You have the latest version|У тебе остання версія|Du hast die neueste Version|Tienes la última versión|Vous avez la dernière version|最新版です|최신 버전입니다|Você tem a versão mais recente|У тебя последняя версия|已是最新版本|已是最新版本
UpdateAvailable|Update available|Є оновлення|Update verfügbar|Actualización disponible|Mise à jour disponible|アップデートあり|업데이트 있음|Atualização disponível|Есть обновление|有可用更新|有可用更新
NoRepo|Available in builds from GitHub Releases.|Працює у збірках з GitHub Releases.|Verfügbar in Builds aus GitHub Releases.|Disponible en las versiones de GitHub Releases.|Disponible dans les versions de GitHub Releases.|GitHub Releases 版で利用できます。|GitHub Releases 빌드에서 사용할 수 있습니다.|Disponível nas versões do GitHub Releases.|Работает в сборках из GitHub Releases.|仅在 GitHub Releases 版本中可用。|僅在 GitHub Releases 版本中可用。
Report|DEVICE REPORT|ЗВІТ ПРО ПРИСТРОЇ|GERÄTEBERICHT|INFORME DE DISPOSITIVOS|RAPPORT DES APPAREILS|デバイスレポート|장치 보고서|RELATÓRIO DE DISPOSITIVOS|ОТЧЁТ ОБ УСТРОЙСТВАХ|设备报告|裝置報告
CopyReport|Copy report|Копіювати звіт|Bericht kopieren|Copiar informe|Copier le rapport|レポートをコピー|보고서 복사|Copiar relatório|Копировать отчёт|复制报告|複製報告
Copied|Copied to clipboard|Скопійовано|In die Zwischenablage kopiert|Copiado al portapapeles|Copié dans le presse-papiers|コピーしました|클립보드에 복사됨|Copiado|Скопировано|已复制|已複製
Continue|Continue|Продовжити|Weiter|Continuar|Continuer|続行|계속|Continuar|Продолжить|继续|繼續
"""
rows = [l.split("|") for l in T.strip().split("\n")]
assert all(len(r) == len(LANGS) + 1 for r in rows), [r[0] for r in rows if len(r) != len(LANGS) + 1]
q = lambda s: '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'
n = len(LANGS)
out = "// Згенеровано tools/i18n.py. Не редагувати вручну.\nuse serde::{Deserialize, Serialize};\n\n"
out += "#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]\npub enum Lang {\n" + "".join(f"    {c},\n" for c, _ in LANGS) + "}\n\n"
out += f"impl Lang {{\n    pub const ALL: [(Lang, &'static str); {n}] = [\n" + "".join(f"        (Lang::{c}, {q(name)}),\n" for c, name in LANGS) + "    ];\n\n"
out += "    pub fn tr(self, t: Text) -> &'static str {\n        TABLE[t as usize][self as usize]\n    }\n}\n\n"
out += "#[derive(Clone, Copy, PartialEq, Debug)]\npub enum Text {\n" + "".join(f"    {r[0]},\n" for r in rows) + "}\n\n"
out += f"#[rustfmt::skip]\nstatic TABLE: [[&str; {n}]; {len(rows)}] = [\n" + "".join("    [" + ", ".join(map(q, r[1:])) + "],\n" for r in rows) + "];\n"
open("src/i18n.rs", "w").write(out)
print(len(rows), "рядків")

# Тексти інсталятора. Запуск: python3 installer/strings.py (генерує strings.nsh).
LANGS = ["English","Ukrainian","German","Spanish","French","Japanese","Korean","PortugueseBR","Russian","SimpChinese","TradChinese"]
T = """
SecProgram|RLight (required)|RLight (обов'язково)|RLight (erforderlich)|RLight (obligatorio)|RLight (requis)|RLight（必須）|RLight(필수)|RLight (obrigatório)|RLight (обязательно)|RLight（必需）|RLight（必要）
SecDesktop|Desktop shortcut|Ярлик на робочому столі|Desktop-Verknüpfung|Acceso directo en el escritorio|Raccourci sur le bureau|デスクトップのショートカット|바탕 화면 바로 가기|Atalho na área de trabalho|Ярлык на рабочем столе|桌面快捷方式|桌面捷徑
SecMenu|Start menu shortcut|Ярлик у меню «Пуск»|Startmenü-Verknüpfung|Acceso directo en el menú Inicio|Raccourci dans le menu Démarrer|スタートメニューのショートカット|시작 메뉴 바로 가기|Atalho no menu Iniciar|Ярлык в меню «Пуск»|开始菜单快捷方式|開始功能表捷徑
SecAutostart|Start with Windows|Запускати разом із Windows|Mit Windows starten|Iniciar con Windows|Lancer avec Windows|Windows 起動時に開始|Windows 시작 시 실행|Iniciar com o Windows|Запускать вместе с Windows|开机启动|開機啟動
CloseApp|Quit RLight from the tray, then press Retry.|Вийди з RLight через значок у треї та натисни «Повторити».|Beenden Sie RLight im Infobereich und klicken Sie auf Wiederholen.|Salga de RLight desde la bandeja y pulse Reintentar.|Quittez RLight depuis la zone de notification, puis cliquez sur Réessayer.|トレイから RLight を終了して「再試行」を押してください。|트레이에서 RLight를 종료한 후 다시 시도를 누르세요.|Feche o RLight pela bandeja e clique em Repetir.|Выйдите из RLight через трей и нажмите «Повторить».|请从托盘退出 RLight，然后点击“重试”。|請從系統匣結束 RLight，然後按「重試」。
DeleteSettings|Also delete RLight settings and profiles?|Видалити також налаштування та профілі RLight?|Auch RLight-Einstellungen und Profile löschen?|¿Eliminar también los ajustes y perfiles de RLight?|Supprimer aussi les paramètres et profils de RLight ?|RLight の設定とプロファイルも削除しますか？|RLight 설정과 프로필도 삭제할까요?|Excluir também as configurações e perfis do RLight?|Удалить также настройки и профили RLight?|是否同时删除 RLight 的设置和配置文件？|是否一併刪除 RLight 的設定與設定檔？
"""
rows = [l.split("|") for l in T.strip().split("\n")]
assert all(len(r) == len(LANGS) + 1 for r in rows)
out = "; Згенеровано strings.py\n" + "".join(f'!insertmacro MUI_LANGUAGE "{l}"\n' for l in LANGS)
for r in rows:
    for lang, text in zip(LANGS, r[1:]):
        out += f'LangString {r[0]} ${{LANG_{lang.upper()}}} "{text.replace(chr(34), "$" + chr(92) + chr(34))}"\n'
open(__file__.replace("strings.py", "strings.nsh"), "w", encoding="utf-8-sig").write(out)

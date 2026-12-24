#!/bin/sh
# Installs Catatan GTA for this user only, without admin rights.
#   ./pasang.sh           build and install
#   ./pasang.sh --copot   remove everything, recorded sessions are kept
set -eu
cd "$(dirname "$0")"
BIN="$HOME/.local/bin"
BAGI="${XDG_DATA_HOME:-$HOME/.local/share}"
UNIT="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
HURUF="$BAGI/fonts/catatan-gta"
ATURAN=catatan-gta-layar

muat_huruf() { ! command -v fc-cache >/dev/null || fc-cache "$BAGI/fonts" 2>/dev/null || true; }
muat_kwin() { gdbus call --session -d org.kde.KWin -o /KWin -m org.kde.KWin.reconfigure >/dev/null 2>&1 || true; }
atur() { kwriteconfig6 --file kwinrulesrc --group "$1" --key "$2" "$3"; }
baca() { kreadconfig6 --file kwinrulesrc --group General --key "$1" --default "$2"; }

# KDE window rule: the second monitor must not take focus from the game.
pasang_aturan() {
    atur $ATURAN Description "Catatan GTA, second monitor"
    atur $ATURAN wmclass local.catatan_gta.layar
    atur $ATURAN wmclassmatch 1
    atur $ATURAN acceptfocus false
    atur $ATURAN acceptfocusrule 2
    atur $ATURAN fsplevel 4
    atur $ATURAN fsplevelrule 2
    case ",$(baca rules '')," in
        *",$ATURAN,"*) ;;
        *) lama=$(baca rules ''); atur General rules "${lama:+$lama,}$ATURAN"; atur General count $(($(baca count 0) + 1)) ;;
    esac
    muat_kwin
}
copot_aturan() {
    case ",$(baca rules '')," in *",$ATURAN,"*) ;; *) return ;; esac
    atur General rules "$(baca rules '' | tr , '\n' | grep -vx "$ATURAN" | paste -sd, -)"
    atur General count $(($(baca count 1) - 1))
    for k in Description wmclass wmclassmatch acceptfocus acceptfocusrule fsplevel fsplevelrule; do
        kwriteconfig6 --file kwinrulesrc --group $ATURAN --key $k --delete ''
    done
    muat_kwin
}

if [ "${1:-}" = --copot ]; then
    systemctl --user disable --now catatan-gta.service 2>/dev/null || true
    systemctl --user stop catatan-gta-layar.service 2>/dev/null || true
    rm -f "$BIN/catatan-gta" "$BIN/catatan-gta-pencatat" "$UNIT/catatan-gta.service" \
        "$BAGI/applications/local.catatan_gta.desktop" "$BAGI/icons/hicolor/scalable/apps/catatan-gta.svg" \
        "$HURUF/Overpass.ttf" "$HURUF/OFL.txt"
    rmdir "$HURUF" 2>/dev/null || true
    muat_huruf
    copot_aturan
    systemctl --user daemon-reload
    echo "Removed. Your recorded sessions are still in $BAGI/catatan-gta"
    exit
fi

if pkg-config --exists gtk4-layer-shell-0; then
    FITUR="--features panel"
else
    FITUR=""
    echo "gtk4-layer-shell is not installed: the strip will be a normal window."
fi
nice -n 19 cargo build --release $FITUR
# An unchanged recorder keeps running, so a session being recorded is not cut in two.
MULAI=restart
cmp -s target/release/catatan-gta-pencatat "$BIN/catatan-gta-pencatat" && MULAI=start
install -Dm755 -t "$BIN" target/release/catatan-gta target/release/catatan-gta-pencatat
install -Dm644 -t "$HURUF" aset/font/Overpass.ttf aset/font/OFL.txt
muat_huruf
install -Dm644 -t "$UNIT" pasang/catatan-gta.service
install -Dm644 -t "$BAGI/icons/hicolor/scalable/apps" pasang/catatan-gta.svg
mkdir -p "$BAGI/applications"
sed "s|@BIN@|$BIN|" pasang/local.catatan_gta.desktop > "$BAGI/applications/local.catatan_gta.desktop"
pasang_aturan
systemctl --user daemon-reload
systemctl --user enable catatan-gta.service
systemctl --user $MULAI catatan-gta.service
echo "Installed. Look for \"Catatan GTA\" in the application menu."

#!/bin/sh
# Pasang Catatan GTA untuk pemakai ini saja, tanpa admin.
#   ./pasang.sh           build dan pasang
#   ./pasang.sh --copot   lepas semuanya, data sesi tetap ada
set -eu
cd "$(dirname "$0")"
BIN="$HOME/.local/bin"
BAGI="${XDG_DATA_HOME:-$HOME/.local/share}"
UNIT="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
ATURAN=catatan-gta-layar

muat_kwin() { gdbus call --session -d org.kde.KWin -o /KWin -m org.kde.KWin.reconfigure >/dev/null 2>&1 || true; }
atur() { kwriteconfig6 --file kwinrulesrc --group "$1" --key "$2" "$3"; }
baca() { kreadconfig6 --file kwinrulesrc --group General --key "$1" --default "$2"; }

# Aturan jendela KDE: layar kedua tidak boleh mengambil fokus dari game.
pasang_aturan() {
    atur $ATURAN Description "Catatan GTA, layar kedua"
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
        "$BAGI/applications/local.catatan_gta.desktop" "$BAGI/icons/hicolor/scalable/apps/catatan-gta.svg"
    copot_aturan
    systemctl --user daemon-reload
    echo "Sudah dilepas. Data sesi masih ada di $BAGI/catatan-gta"
    exit
fi

if pkg-config --exists gtk4-layer-shell-0; then
    FITUR="--features panel"
else
    FITUR=""
    echo "gtk4-layer-shell belum ada: mode ringkas akan jadi jendela biasa."
fi
nice -n 19 cargo build --release $FITUR
# Pencatat yang tidak berubah dibiarkan jalan, supaya sesi yang sedang dicatat tidak terpotong.
MULAI=restart
cmp -s target/release/catatan-gta-pencatat "$BIN/catatan-gta-pencatat" && MULAI=start
install -Dm755 -t "$BIN" target/release/catatan-gta target/release/catatan-gta-pencatat
install -Dm644 -t "$UNIT" pasang/catatan-gta.service
install -Dm644 -t "$BAGI/icons/hicolor/scalable/apps" pasang/catatan-gta.svg
mkdir -p "$BAGI/applications"
sed "s|@BIN@|$BIN|" pasang/local.catatan_gta.desktop > "$BAGI/applications/local.catatan_gta.desktop"
pasang_aturan
systemctl --user daemon-reload
systemctl --user enable catatan-gta.service
systemctl --user $MULAI catatan-gta.service
echo "Terpasang. Cari \"Catatan GTA\" di menu aplikasi."

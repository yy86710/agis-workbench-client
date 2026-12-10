# 由 logo.png 重新生成全部 Windows/macOS 图标
# 用法：python3 tools/make-icons.py 你的logo.png
import sys
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
ICONS = ROOT / "src-tauri" / "icons"
SRC = Path(sys.argv[1]) if len(sys.argv) > 1 else ICONS / "source-logo.png"

base = Image.open(SRC).convert("RGBA")
if base.size != (512, 512):
    base = base.resize((512, 512), Image.LANCZOS)
base.save(ICONS / "source-logo.png")

base.save(ICONS / "icon.ico", sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])
base.resize((32, 32), Image.LANCZOS).save(ICONS / "32x32.png")
base.resize((128, 128), Image.LANCZOS).save(ICONS / "128x128.png")
base.resize((256, 256), Image.LANCZOS).save(ICONS / "128x128@2x.png")
base.resize((512, 512), Image.LANCZOS).save(ICONS / "icon.png")
base.save(ICONS / "icon.icns", sizes=[(16, 16), (32, 32), (64, 64), (128, 128), (256, 256), (512, 512)])

store = {
    "Square30x30Logo.png": 30, "Square44x44Logo.png": 44, "Square71x71Logo.png": 71,
    "Square89x89Logo.png": 89, "Square107x107Logo.png": 107, "Square142x142Logo.png": 142,
    "Square150x150Logo.png": 150, "Square284x284Logo.png": 284, "Square310x310Logo.png": 310,
    "StoreLogo.png": 50,
}
for name, size in store.items():
    base.resize((size, size), Image.LANCZOS).save(ICONS / name)

print(f"图标已从 {SRC} 重新生成到 {ICONS}")

"""Small test block: checks that modelling and export work."""

from pathlib import Path

from build123d import *

# --- Parameters (mm) ---
length = 40.0
width = 25.0
height = 10.0
hole_diameter = 6.0
corner_radius = 4.0
top_chamfer = 1.0

# --- Model ---
with BuildPart() as block:
    Box(length, width, height, align=(Align.CENTER, Align.CENTER, Align.MIN))
    fillet(block.edges().filter_by(Axis.Z), corner_radius)
    chamfer(block.faces().sort_by(Axis.Z)[-1].edges(), top_chamfer)
    with Locations((0, 0, height)):
        Hole(hole_diameter / 2)

part = block.part

# --- Export ---
if __name__ == "__main__":
    out = Path(__file__).resolve().parent.parent / "exports"
    out.mkdir(exist_ok=True)
    export_step(part, str(out / "test_block.step"))
    export_stl(part, str(out / "test_block.stl"))
    size = part.bounding_box().size
    print(f"Size: {size.X:.2f} x {size.Y:.2f} x {size.Z:.2f} mm, "
          f"volume {part.volume:.0f} mm3, valid: {part.is_valid}")

    # --- Show in OCP CAD Viewer (start it first, see README.md) ---
    from ocp_viewer import show

    show(part, names=["test_block"])

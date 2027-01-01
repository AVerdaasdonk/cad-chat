"""Clip-on extension cable hook for a lawnmower handlebar.

Hangs on a horizontal bar. The cable hangs directly below the bar, so the hook
does not twist. Print it flat on its side, as exported, without supports.
"""

from math import asin, cos, degrees, radians, sin, sqrt
from pathlib import Path

from build123d import *

# --- Parameters (mm) ---
bar_diameter = 18.78    # measured on the Bosch Rotak 320 handlebar
bar_clearance = 0.4     # extra room; increase if the clip is too tight
snap_ratio = 0.92       # clip opening / bar diameter; lower = firmer snap
hook_inner_width = 70.0 # room for the coiled cable
drop = 75.0             # bar centre to centre of the hook curve
thickness = 7.0         # hook thickness
clip_wall = 4.5         # clip thickness at the flexible side
width = 25.0            # width along the bar (print height)
tip_angle = 10.0        # how far the hook tip curls up, degrees
opening_angle = -45.0   # direction of the clip opening, degrees
edge_chamfer = 1.0

# --- Derived ---
r_bar = (bar_diameter + bar_clearance) / 2
r_stem = r_bar + thickness / 2
r_hook = (hook_inner_width + thickness) / 2
# Direction in which the stem is tangent to both the clip and the hook curve
ny = (r_hook - r_stem) / drop
normal = Vector(-sqrt(1 - ny**2), ny)
hook_center = Vector(0, -drop)
half_opening = degrees(asin(snap_ratio * bar_diameter / 2 / r_bar))


def polar(radius, angle):
    return Vector(radius * cos(radians(angle)), radius * sin(radians(angle)))


def clip_profile():
    """Ring that is thickest at the stem and thinner at the flexible side."""
    far = 4 * r_bar
    with BuildSketch() as s:
        with Locations(normal * ((thickness - clip_wall) / 2)):
            Circle(r_bar + (thickness + clip_wall) / 2)
        Circle(r_bar, mode=Mode.SUBTRACT)
        with BuildLine():
            Polyline((0, 0), polar(far, opening_angle - half_opening),
                     polar(far * 2, opening_angle),
                     polar(far, opening_angle + half_opening), close=True)
        make_face(mode=Mode.SUBTRACT)
        fillet(s.vertices(), 1.5)
    return s.sketch


def hook_profile():
    stem_top = normal * r_stem
    stem_bottom = hook_center + normal * r_hook
    tip = hook_center + polar(r_hook, tip_angle)
    with BuildSketch() as s:
        with BuildLine() as path:
            Line(stem_top, stem_bottom)
            ThreePointArc(stem_bottom, hook_center + Vector(0, -r_hook), tip)
        trace(path.line, line_width=thickness)
        with Locations(tip):
            Circle(thickness / 2)
    return s.sketch


profile = clip_profile() + hook_profile()
part = extrude(profile, amount=width)
end_faces = part.faces().filter_by(Axis.Z)
part = chamfer(end_faces.edges(), edge_chamfer)

# Thin slice of the clip, to check the fit before printing the whole hook
fit_test = extrude(clip_profile(), amount=6)

if __name__ == "__main__":
    out = Path(__file__).resolve().parent.parent / "exports"
    out.mkdir(exist_ok=True)
    for name, shape in (("mower_cable_hook", part),
                        ("mower_cable_hook_fit_test", fit_test)):
        export_step(shape, str(out / f"{name}.step"))
        export_stl(shape, str(out / f"{name}.stl"))
    size = part.bounding_box().size
    print(f"Size: {size.X:.1f} x {size.Y:.1f} x {size.Z:.1f} mm, "
          f"volume {part.volume / 1000:.1f} cm3, valid: {part.is_valid}")

    from ocp_viewer import show

    # The bar is only a reference and is not exported
    bar = Pos(0, 0, width / 2) * Cylinder(bar_diameter / 2, width * 3)
    show(part, bar, names=["hook", "handlebar (reference)"],
         colors=["orange", "gray"], alphas=[1.0, 0.3])

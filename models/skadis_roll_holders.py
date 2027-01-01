"""Roll holders for an IKEA SKADIS pegboard: bin bags, foil and cling film.

Each holder is a cradle with a hinged lid. The cradle is made of two halves that
join in the middle; long lids are split too. All parts print standing on end,
without supports. Open the lid to drop a roll in; the bag or foil comes out
through the slot between the lid and the front edge.

Axes: X = away from the board (board face at X=0), Y = up, Z = along the roll.
"""

from dataclasses import dataclass
from math import acos, asin, atan2, cos, degrees, radians, sin
from pathlib import Path

from build123d import *

# --- SKADIS pegboard (mm) ---
slot_pitch = 40.0       # between slots in a row or column; columns are staggered
board_thickness = 5.0
board_clearance = 0.5
hook_width = 4.4        # slot is 5 wide
neck_height = 6.0
hook_height = 11.8      # must pass through the 15 mm rounded slot
hook_leg = 3.5          # thickness of the part behind the board

# --- Shared holder settings (mm) ---
plate = 1.6             # back plate
wall = 1.6
cap = 2.4               # end caps
window_rim = 5.0        # material left around the openings in the back plate
joint_overlap = 10.0
joint_clearance = 0.15
tooth_pitch = 4.0
tooth_height = 2.0

# --- Lid and hinge (mm) ---
lid_wall = 1.6
lid_gap = 0.3           # lid above the ledge it rests on
lid_end_gap = 0.4       # lid to side panel, each end
ledge = 2.0
rod_radius = 3.0
rod_x = 5.4             # rod centre from the board
rod_clearance = 0.15
clip_wall = 1.6
neck = 1.8              # strip that carries the rod
neck_angle = 235.0      # direction from the rod to the neck, degrees
max_opening = 85.0      # lid travel, degrees
max_print_height = 245.0


@dataclass
class Holder:
    name: str
    roll_length: float
    inner_diameter: float   # roll diameter plus room to turn
    hook_spacing: float     # multiple of 20; odd multiples use staggered columns
    front_height: float     # front edge above the roll centre
    slot: float             # opening between front edge and lid
    teeth: bool = False

    @property
    def length(self):
        return self.hook_spacing + hook_width

    @property
    def inner_length(self):
        return self.length - 2 * (cap + ledge)

    @property
    def radius(self):
        return self.inner_diameter / 2

    @property
    def center(self):
        return Vector(plate + self.radius, 0)

    @property
    def low(self):
        return -self.radius - wall

    @property
    def slots_y(self):
        """Centre height of the hook pattern."""
        return self.low + 27

    @property
    def lid_radius(self):
        """Middle of the lid wall."""
        return self.radius + wall + lid_gap + lid_wall / 2

    @property
    def rod(self):
        return Vector(rod_x, max(self.slots_y + 28, self.lid_radius))

    @property
    def lid_end_angle(self):
        edge = self.front_height + (3.3 if self.teeth else 0)
        return degrees(asin((edge + self.slot) / self.lid_radius))

    @property
    def lid_length(self):
        return self.length - 2 * (cap + lid_end_gap)

    @property
    def staggered(self):
        return round(self.hook_spacing / (slot_pitch / 2)) % 2 == 1


HOLDERS = [
    Holder("bin_bags", 245, 45 + 8, 260, 6, 8),
    Holder("pedal_bin_bags", 140, 55 + 8, 160, 6, 8),
    Holder("foil", 290, 35 + 7, 300, 10, 6, teeth=True),
]


def u_shape(cx, radius, top):
    """Filled U: half circle below the roll centre, straight sides above it."""
    return (Pos(cx, 0) * Circle(radius)
            + Pos(cx, top / 2) * Rectangle(2 * radius, top))


def hook(y):
    """Hook seated in a slot, where y is the slot centre."""
    bottom = y - 6.2  # the neck rests just above the rounded slot end
    back = -(board_thickness + board_clearance)
    pts = [(0.5, bottom), (back, bottom), (back, bottom - (hook_height - neck_height)),
           (back - hook_leg + 1.5, bottom - (hook_height - neck_height)),
           (back - hook_leg, bottom - (hook_height - neck_height) + 1.5),
           (back - hook_leg, bottom + neck_height - 1.5),
           (back - hook_leg + 1.5, bottom + neck_height), (0.5, bottom + neck_height)]
    return extrude(make_face(Polyline(*pts, close=True)), amount=hook_width)


def polar(radius, angle):
    return Vector(radius * cos(radians(angle)), radius * sin(radians(angle)))


def lid_line(h):
    """Angle at which the straight part of the lid meets the curved part."""
    d = h.rod - h.center
    return degrees(atan2(d.Y, d.X) - acos(min(1, h.lid_radius / d.length)))


def lid_band(h, inner, outer, start=0.0, end_angle=None):
    """Lid-shaped band between two offsets from the middle of the lid wall."""
    a = lid_line(h)
    b = h.lid_end_angle if end_angle is None else end_angle
    n = polar(1, a)
    along = polar(1, a - 90)
    c, p = h.center, h.rod + along * start
    ri, ro = h.lid_radius + inner, h.lid_radius + outer
    mid = (a + b) / 2
    with BuildSketch() as s:
        with BuildLine():
            Line(p + n * outer, c + polar(ro, a))
            ThreePointArc(c + polar(ro, a), c + polar(ro, mid), c + polar(ro, b))
            Line(c + polar(ro, b), c + polar(ri, b))
            ThreePointArc(c + polar(ri, b), c + polar(ri, mid), c + polar(ri, a))
            Line(c + polar(ri, a), p + n * inner)
            Line(p + n * inner, p + n * outer)
        make_face()
    return s.sketch


def lid_profile(h):
    half = lid_wall / 2
    hole = rod_radius + rod_clearance
    at_rod = Pos(h.rod.X, h.rod.Y)
    band = lid_band(h, -half, half)
    # Finger tab along the front edge
    b = h.lid_end_angle
    tab = make_face(Polyline(
        *[h.center + polar(r, b) + polar(t, b + 90) for r, t in (
            (h.lid_radius - half, 0), (h.lid_radius + 5, 0),
            (h.lid_radius + 5, lid_wall), (h.lid_radius - half, lid_wall))],
        close=True))
    # Clip: open where the neck passes while the lid turns
    side = degrees(asin(neck / 2 / rod_radius)) + 1.5
    a0, a1 = neck_angle - max_opening - side, neck_angle + side
    far = 4 * rod_radius
    mouth = make_face(Polyline((0, 0), polar(far, a0), polar(2 * far, (a0 + a1) / 2),
                               polar(far, a1), close=True))
    profile = band + tab + at_rod * Circle(hole + clip_wall)
    return profile - at_rod * Circle(hole) - at_rod * mouth


def sleeve_steps(make_ring, z0, thickness):
    """Stepped 45 degree underside (one step per layer): no supports needed."""
    steps = round(thickness / 0.2)
    return [Pos(0, 0, z0 - (steps - i) * 0.2)
            * extrude(make_ring(min((i + 0.5) * 0.2, thickness)), amount=0.2)
            for i in range(steps)]


def make_lid_half(h, collar):
    half = h.lid_length / 2
    part = extrude(lid_profile(h), amount=half)
    if collar:
        edge = lid_wall / 2
        gap = joint_clearance
        stop = h.lid_end_angle + 12     # stay clear of the finger tab

        def ring(t, inner=-0.5):
            return lid_band(h, edge + inner, edge + t, start=7, end_angle=stop)

        z0 = half - joint_overlap
        part += Pos(0, 0, z0) * extrude(ring(gap + wall), amount=joint_overlap)
        part += Pos(0, 0, half) * extrude(ring(gap + wall, gap), amount=joint_overlap)
        part += sleeve_steps(ring, z0, gap + wall)
    return part


def make_lid(h):
    """Lid parts in print position, and the same parts placed on the holder."""
    z = cap + lid_end_gap
    if h.lid_length <= max_print_height:
        lid = extrude(lid_profile(h), amount=h.lid_length)
        return {"lid": lid}, [Pos(0, 0, z) * lid]
    right = make_lid_half(h, collar=True)
    left_up = mirror(make_lid_half(h, collar=False), about=Plane.XY)
    return ({"lid_left": Rot(180, 0, 0) * left_up, "lid_right": right},
            [Pos(0, 0, h.length - z) * left_up, Pos(0, 0, z) * right])


def open_lid(h, parts, angle):
    about = Axis((h.rod.X, h.rod.Y, 0), (0, 0, 1))
    return [p.rotate(about, angle) for p in parts]


def make_half(h, hook_offsets, collar):
    """One half, standing on its end cap at Z=0."""
    r = h.radius
    cx = h.center.X
    top = h.front_height
    half = h.length / 2
    low, slots_y, rod = h.low, h.slots_y, h.rod
    plate_top = rod.Y - 6
    front = cx + r + wall
    at_rod = Pos(rod.X, rod.Y)
    board_side = Pos(50, 0) * Rectangle(100, 400)   # keeps everything at X >= 0

    shell = (u_shape(cx, r + wall, top) - u_shape(cx, r, top + 50)) & board_side
    back = Pos(plate / 2, (low + plate_top) / 2) * Rectangle(plate, plate_top - low)
    # Hinge rod on a slanted neck above the back plate
    n = polar(neck / 2, neck_angle + 90)
    foot = rod + polar(8, neck_angle)
    strip = make_face(Polyline(rod + n, rod - n, foot - n, foot + n, close=True))
    strip = strip & board_side
    hinge = at_rod * Circle(rod_radius) + strip
    section = shell + back + hinge

    # Side panel: covers the end of the lid and the hinge
    a = lid_line(h)
    edge = lid_wall / 2
    side_panel = (Pos(cx, 0) * Circle(h.lid_radius + edge)
                  + at_rod * Circle(rod_radius + rod_clearance + clip_wall)
                  + make_face(Polyline(
                      (0, low), (cx, low), (cx, 0), h.center + polar(h.lid_radius + edge, a),
                      rod + polar(edge, a), (0, rod.Y), close=True))) & board_side

    part = extrude(section, amount=half) + extrude(side_panel, amount=cap)

    # Ledge that the closed lid rests on
    b0 = h.lid_end_angle
    far = 3 * r
    wedge = Pos(cx, 0) * make_face(Polyline(
        (0, 0), polar(far, b0), polar(far * 1.5, (a + b0) / 2), polar(far, a), close=True))
    rest = (Pos(cx, 0) * (Circle(r + wall) - Circle(r))) & wedge
    part += Pos(0, 0, cap) * extrude(rest, amount=ledge)

    if h.teeth:
        # Blade on the front edge, leaning 45 degrees outwards, cut into teeth
        u = Vector(cos(radians(45)), sin(radians(45)))
        root = Vector(front - wall / 2, top - 0.6)
        tip = root + u * 5.5
        side = Vector(-u.Y, u.X)
        blade = make_face(Polyline(root + side * 1.1, tip + side * 0.3,
                                   tip - side * 0.3, Vector(front, top - 3.5),
                                   Vector(front - wall, top - 3.5),
                                   Vector(front - wall, top), close=True))
        blade = extrude(blade, amount=half)
        notches = []
        count = int(half / tooth_pitch) + 1
        for i in range(count):
            z = half - tooth_pitch * i      # a notch is centred on the joint
            pl = Plane(origin=(tip.X, tip.Y, z), x_dir=(0, 0, 1),
                       z_dir=(side.X, side.Y, 0))
            # local x = along the roll; local y is +/- the blade direction
            sign = 1 if pl.y_dir.dot(Vector(u.X, u.Y, 0)) > 0 else -1
            tri = make_face(Polyline(
                (-tooth_pitch / 2, 0.01 * sign), (tooth_pitch / 2, 0.01 * sign),
                (0, -tooth_height * sign), close=True))
            notches.append(extrude(pl * tri, amount=3, both=True))
        part = part + (blade - notches)

    if collar:
        # Sleeve around the outside that aligns and overlaps the other half
        gap = joint_clearance
        zone = Pos(50 + 4, (top - 4) / 2 - 50) * Rectangle(100, top - 4 + 100)
        z0 = half - joint_overlap
        solid = u_shape(cx, r + wall + gap + wall, top)
        ring = (solid - u_shape(cx, r + wall - 0.5, top)) & zone
        loose = (solid - u_shape(cx, r + wall + gap, top)) & zone
        part += Pos(0, 0, z0) * extrude(ring, amount=joint_overlap)
        part += Pos(0, 0, half) * extrude(loose, amount=joint_overlap)

        def ring_at(t):
            return ((u_shape(cx, r + wall + t, top)
                     - u_shape(cx, r + wall - 0.5, top)) & zone)

        part += sleeve_steps(ring_at, z0, wall + gap)

    # Diamond openings in the back plate: 45 degree sides need no supports
    d = (plate_top - low) / 2 - window_rim
    z_min, z_max = cap + ledge + 4, half - 6
    count = int((z_max - z_min + window_rim) // (2 * d + window_rim))
    if count:
        pitch = (z_max - z_min) / count
        for i in range(count):
            z = z_min + pitch * (i + 0.5)
            pl = Plane(origin=(0, (plate_top + low) / 2, z), x_dir=(0, 1, 0), z_dir=(1, 0, 0))
            diamond = make_face(Polyline((d, 0), (0, d), (-d, 0), (0, -d), close=True))
            part -= extrude(pl * diamond, amount=plate)

    for dy in hook_offsets:
        part += hook(slots_y + dy)
    return part


def make_holder(h):
    """Both halves in print position, plus the assembled view."""
    half_pitch = slot_pitch / 2
    # Seen from the front of the board, Z runs from right to left
    right = make_half(h, (half_pitch, -half_pitch), collar=True)
    # A staggered column has its slot halfway between the right-hand slots
    left_offsets = (0,) if h.staggered else (half_pitch, -half_pitch)
    left_up = mirror(make_half(h, left_offsets, collar=False), about=Plane.XY)
    left_assembled = Pos(0, 0, h.length) * left_up
    left_print = Rot(180, 0, 0) * left_up
    return right, left_print, left_assembled


def make_hook_test():
    """Small plate with two hooks, to check the fit on the board."""
    test = Pos(plate / 2, 0) * Box(plate, 58, 8, align=(Align.CENTER, Align.CENTER, Align.MIN))
    return test + hook(20) + hook(-20)


if __name__ == "__main__":
    out = Path(__file__).resolve().parent.parent / "exports"
    out.mkdir(exist_ok=True)

    def save(shape, name):
        export_step(shape, str(out / f"{name}.step"))
        export_stl(shape, str(out / f"{name}.stl"))
        s = shape.bounding_box().size
        print(f"{name}: {s.X:.1f} x {s.Y:.1f} x {s.Z:.1f} mm, "
              f"{shape.volume / 1000:.1f} cm3, solids {len(shape.solids())}, "
              f"valid {shape.is_valid}")

    save(make_hook_test(), "skadis_hook_test")
    shown, names, colors = [], [], []
    x = 0
    for h in HOLDERS:
        right, left_print, left = make_holder(h)
        save(left_print, f"skadis_{h.name}_left")
        save(right, f"skadis_{h.name}_right")
        lid_files, lid_parts = make_lid(h)
        for name, shape in lid_files.items():
            save(shape, f"skadis_{h.name}_{name}")
        # Viewer: roll horizontal, holders above each other, lids half open
        view = Pos(0, 0, -x) * Rot(90, 0, 0)
        shown += [view * left, view * right]
        names += [f"{h.name} left", f"{h.name} right"]
        colors += ["orange", "steelblue"]
        for i, lid in enumerate(open_lid(h, lid_parts, 40)):
            shown.append(view * lid)
            names.append(f"{h.name} lid {i + 1}")
            colors.append("lightgray")
        x += 130

    from ocp_viewer import show

    show(*shown, names=names, colors=colors)

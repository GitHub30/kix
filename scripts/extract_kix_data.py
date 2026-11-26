#!/usr/bin/env python3
"""
Extracts 1mm-precision (i32 millimeters) Kansai International Airport (KIX / RJBB)
geospatial data from real OpenStreetMap XML and generates rust-engine/src/map_data.rs.

Coordinate System (Right-Handed Y-Up, 1 unit = 1 mm in i32):
  Origin: 34.4342000°N, 135.2440000°E, MSL 0.000m (Terminal 1 Main Building Center)
  +X = True East (mm)
  +Y = Altitude AMSL (mm)
  +Z = True South (mm)  [-Z = True North]
"""
import json, math, os, sys

SCRATCH = "/home/antigravity/.gemini/jetski/brain/v1/default/jetski_remote_agents_3p_devbox/e21acdd5-3db8-45cb-a444-1772af6f0f6e/scratch"
OUT_PATH = "/home/antigravity/GitHub30/kix/rust-engine/src/map_data.rs"

d = json.load(open(f"{SCRATCH}/kix_extracted.json"))

# Convert (east_mm, north_mm) -> (x_mm = east_mm, z_mm = -north_mm)
def xz(p):
    return (int(p[0]), int(-p[1]))

def poly_dedup(pts):
    out = []
    for p in pts:
        q = xz(p)
        if not out or (abs(q[0] - out[-1][0]) > 50 or abs(q[1] - out[-1][1]) > 50):
            out.append(q)
    if len(out) > 2 and abs(out[0][0] - out[-1][0]) <= 50 and abs(out[0][1] - out[-1][1]) <= 50:
        out.pop()
    return out

def line_dedup(pts):
    out = []
    for p in pts:
        q = xz(p)
        if not out or (abs(q[0] - out[-1][0]) > 100 or abs(q[1] - out[-1][1]) > 100):
            out.append(q)
    return out

def signed_area_xz(pts):
    # In XZ plane (+X right, +Z down), shoelace area
    s = 0.0
    n = len(pts)
    for i in range(n):
        x1, z1 = pts[i]
        x2, z2 = pts[(i + 1) % n]
        s += (x1 * z2 - x2 * z1)
    return 0.5 * s

# 1. Island coastline polygon
island_poly = poly_dedup(d["island_coast"][0])
# Ensure consistent orientation: positive area in (X, Z) means CW when viewed from +Y; let's normalize to negative (CCW when viewed from +Y)
if signed_area_xz(island_poly) > 0:
    island_poly.reverse()

# 2. Mainland coastline polyline (Rinku Town side)
mainland_line = line_dedup(d["mainland_coast"][0])

# 3. Breakwaters
breakwaters = [line_dedup(bw) for bw in d["breakwaters"] if len(bw) >= 2]

# 4. Runways (exact endpoints)
runways = []
for rw in d["runways"]:
    p0 = xz(rw["pts"][0])
    p1 = xz(rw["pts"][-1])
    runways.append((rw["ref"], int(round(rw["width"] * 1000)), p0, p1))

# 5. Taxiways (all 370 real OSM taxiway segments)
taxiways = []
for tw in d["taxiways"]:
    pts = line_dedup(tw["pts"])
    if len(pts) >= 2:
        taxiways.append(pts)

# 6. Aprons
aprons = []
for ap in d["aprons"]:
    pts = poly_dedup(ap)
    if len(pts) >= 3:
        if signed_area_xz(pts) > 0:
            pts.reverse()
        aprons.append(pts)

# 7. Buildings categorized
SPECIAL_IDS = {
    "61818937",  # Terminal 1 (dedicated Renzo Piano generator)
    "153634830", # Aeroplaza / Hotel Nikko (dedicated generator)
    "287112885", # Kansai Airport Station (dedicated generator)
    "529106758", # Control Tower 86.4m (dedicated generator)
    "385684371", # MLIT Office 8F (dedicated generator)
    "185622234", # Terminal 2 Domestic (dedicated generator)
    "491526306", # Terminal 2 International (dedicated generator)
}

generic_buildings = []
t1_outline = []
for b in d["buildings"]:
    pts = poly_dedup(b["pts"])
    if len(pts) < 3:
        continue
    if signed_area_xz(pts) > 0:
        pts.reverse()
    if b["id"] == "61818937":
        t1_outline = pts
        continue
    if b["id"] in SPECIAL_IDS:
        continue
    # Determine realistic height (mm) and architectural style ID
    # style: 0=cargo/warehouse, 1=parking garage, 2=office/glass, 3=skyview/landmark, 4=hangar/industrial
    nm = b["name"]
    h_mm = 11000
    style = 0
    if b["height"]:
        try:
            h_mm = int(float(b["height"].replace("m","")) * 1000)
        except:
            pass
    elif b["levels"]:
        try:
            lv = int(float(b["levels"]))
            h_mm = max(5000, lv * 3800)
        except:
            pass
    if "駐車場" in nm or b["kind"] == "parking":
        style = 1
        h_mm = 18500
    elif "スカイビュー" in nm:
        style = 3
        h_mm = 22000
    elif "航空会社" in nm or "新関西国際空港ビル" in nm or "合同庁舎" in nm or "代理店" in nm:
        style = 2
        if h_mm < 18000:
            h_mm = 26000
    elif "貨物" in nm or "カーゴ" in nm or "輸出" in nm or "輸入" in nm or "機内食" in nm:
        style = 0
        h_mm = 12500
    elif "海上保安" in nm:
        style = 4
        h_mm = 15000
    else:
        # Estimate by footprint area
        area_m2 = abs(signed_area_xz(pts)) / 1e6
        if area_m2 > 4000:
            style = 0
            h_mm = 13000
        elif area_m2 > 1200:
            style = 2
            h_mm = 16000
        else:
            style = 0
            h_mm = 8500
    generic_buildings.append((style, h_mm, pts))

# 8. Fuel Storage Tanks (center_x, center_z, radius_mm)
tanks = []
for st in d["storage_tanks"]:
    pts = poly_dedup(st)
    if len(pts) < 3: continue
    cx = int(round(sum(p[0] for p in pts) / len(pts)))
    cz = int(round(sum(p[1] for p in pts) / len(pts)))
    r = int(round(sum(math.hypot(p[0]-cx, p[1]-cz) for p in pts) / len(pts)))
    if r > 2000:
        tanks.append((cx, cz, r))

# 9. Solar panel polygon
solar_polys = []
for sp in d["solar_panels"]:
    pts = poly_dedup(sp)
    if len(pts) >= 3:
        if signed_area_xz(pts) > 0:
            pts.reverse()
        solar_polys.append(pts)

# 10. Sky Gate Bridge R main centerline (longest bridge motorway way)
bridge_lines = []
for bw in d["bridge_ways"]:
    if bw["highway"] in ("motorway", "motorway_link"):
        pts = line_dedup(bw["pts"])
        if len(pts) >= 2:
            bridge_lines.append((1 if bw["highway"] == "motorway" else 0, pts))

# 11. Railways
rail_lines = []
for rl in d["railways"]:
    pts = line_dedup(rl["pts"])
    if len(pts) >= 2:
        rail_lines.append(pts)

# 12. Parking positions (aircraft gates: x_mm, z_mm, heading_mdeg)
# Filter well-spaced gates for placing realistic aircraft & markings
gates = []
for pp in d["parking_positions"]:
    if len(pp["pts"]) >= 2:
        p0 = xz(pp["pts"][0])
        p1 = xz(pp["pts"][-1])
        dx = p1[0] - p0[0]
        dz = p1[1] - p0[1]
        L = math.hypot(dx, dz)
        if L > 5000:
            # Heading in radians (atan2(dx, dz)) -> milli-degrees
            ang = int(round(math.degrees(math.atan2(dx, dz)) * 1000))
            gates.append((p0[0], p0[1], p1[0], p1[1], ang))

print(f"Summary: island={len(island_poly)}pts, mainland={len(mainland_line)}pts, runways={len(runways)}, taxiways={len(taxiways)}, aprons={len(aprons)}, buildings={len(generic_buildings)}, t1={len(t1_outline)}pts, tanks={len(tanks)}, bridges={len(bridge_lines)}, rails={len(rail_lines)}, gates={len(gates)}")

# Emit Rust source file
os.makedirs(os.path.dirname(OUT_PATH), exist_ok=True)
with open(OUT_PATH, "w") as f:
    f.write("// AUTO-GENERATED by scripts/extract_kix_data.py from real OpenStreetMap & AIP Japan KIX/RJBB data.\n")
    f.write("// Precision: 1mm (i32 millimeters). Origin: 34.4342000°N, 135.2440000°E, MSL 0.000m.\n")
    f.write("// Right-handed Y-up: +X = East (mm), +Y = Up (mm), +Z = South (mm).\n\n")
    f.write("#![allow(dead_code)]\n\n")
    f.write("pub const ORIGIN_LAT_DEG: f64 = 34.4342000;\n")
    f.write("pub const ORIGIN_LON_DEG: f64 = 135.2440000;\n")
    f.write("pub const ISLAND_ELEV_MM: i32 = 5_300;\n")
    f.write("// Airport local axes: U = NE along RWY 06R/24L (heading 51.0 deg), V = NW toward Island 2\n")
    f.write("pub const AXIS_UX: f64 = 0.7771459614569709;\n")
    f.write("pub const AXIS_UZ: f64 = -0.6293203910498375;\n")
    f.write("pub const AXIS_VX: f64 = -0.6293203910498375;\n")
    f.write("pub const AXIS_VZ: f64 = -0.7771459614569709;\n\n")

    def write_pts(name, pts):
        f.write(f"pub const {name}: &[[i32; 2]] = &[\n")
        for i in range(0, len(pts), 6):
            row = ", ".join(f"[{p[0]}, {p[1]}]" for p in pts[i:i+6])
            f.write(f"    {row},\n")
        f.write("];\n\n")

    write_pts("ISLAND_COAST", island_poly)
    write_pts("MAINLAND_COAST", mainland_line)
    write_pts("T1_OUTLINE", t1_outline)

    f.write("pub const BREAKWATERS: &[&[[i32; 2]]] = &[\n")
    for bw in breakwaters:
        row = ", ".join(f"[{p[0]}, {p[1]}]" for p in bw)
        f.write(f"    &[{row}],\n")
    f.write("];\n\n")

    f.write("// (ref_code, width_mm, [x0, z0], [x1, z1])\n")
    f.write("pub const RUNWAYS: &[(&str, i32, [i32; 2], [i32; 2])] = &[\n")
    for ref, w_mm, p0, p1 in runways:
        f.write(f"    (\"{ref}\", {w_mm}, [{p0[0]}, {p0[1]}], [{p1[0]}, {p1[1]}]),\n")
    f.write("];\n\n")

    # Pack taxiways into flat array + offsets for minimal binary size
    tw_pts = []
    tw_ranges = []
    for tw in taxiways:
        start = len(tw_pts)
        tw_pts.extend(tw)
        tw_ranges.append((start, len(tw)))
    write_pts("TAXIWAY_PTS", tw_pts)
    f.write("pub const TAXIWAY_RANGES: &[(u16, u16)] = &[\n")
    for i in range(0, len(tw_ranges), 8):
        row = ", ".join(f"({s}, {l})" for s, l in tw_ranges[i:i+8])
        f.write(f"    {row},\n")
    f.write("];\n\n")

    # Aprons
    ap_pts = []
    ap_ranges = []
    for ap in aprons:
        start = len(ap_pts)
        ap_pts.extend(ap)
        ap_ranges.append((start, len(ap)))
    write_pts("APRON_PTS", ap_pts)
    f.write("pub const APRON_RANGES: &[(u16, u16)] = &[\n")
    for s, l in ap_ranges:
        f.write(f"    ({s}, {l}),\n")
    f.write("];\n\n")

    # Buildings
    b_pts = []
    b_meta = []
    for style, h_mm, pts in generic_buildings:
        start = len(b_pts)
        b_pts.extend(pts)
        b_meta.append((start, len(pts), style, h_mm))
    write_pts("BLDG_PTS", b_pts)
    f.write("// (start_idx, len, style_id, height_mm)\n")
    f.write("pub const BLDG_META: &[(u16, u16, u8, i32)] = &[\n")
    for i in range(0, len(b_meta), 4):
        row = ", ".join(f"({s}, {l}, {st}, {h})" for s, l, st, h in b_meta[i:i+4])
        f.write(f"    {row},\n")
    f.write("];\n\n")

    # Tanks
    f.write("// (cx_mm, cz_mm, radius_mm)\n")
    f.write("pub const FUEL_TANKS: &[[i32; 3]] = &[\n")
    for cx, cz, r in tanks:
        f.write(f"    [{cx}, {cz}, {r}],\n")
    f.write("];\n\n")

    # Solar polygons
    f.write("pub const SOLAR_POLYS: &[&[[i32; 2]]] = &[\n")
    for sp in solar_polys:
        row = ", ".join(f"[{p[0]}, {p[1]}]" for p in sp)
        f.write(f"    &[{row}],\n")
    f.write("];\n\n")

    # Bridge ways
    br_pts = []
    br_meta = []
    for is_main, pts in bridge_lines:
        start = len(br_pts)
        br_pts.extend(pts)
        br_meta.append((start, len(pts), is_main))
    write_pts("BRIDGE_PTS", br_pts)
    f.write("pub const BRIDGE_META: &[(u16, u16, u8)] = &[\n")
    for s, l, m in br_meta:
        f.write(f"    ({s}, {l}, {m}),\n")
    f.write("];\n\n")

    # Railways
    rl_pts = []
    rl_ranges = []
    for rl in rail_lines:
        start = len(rl_pts)
        rl_pts.extend(rl)
        rl_ranges.append((start, len(rl)))
    write_pts("RAIL_PTS", rl_pts)
    f.write("pub const RAIL_RANGES: &[(u16, u16)] = &[\n")
    for i in range(0, len(rl_ranges), 8):
        row = ", ".join(f"({s}, {l})" for s, l in rl_ranges[i:i+8])
        f.write(f"    {row},\n")
    f.write("];\n\n")

    # Gates (parking positions)
    f.write("// (x0_mm, z0_mm, x1_mm, z1_mm, heading_mdeg)\n")
    f.write("pub const GATES: &[[i32; 5]] = &[\n")
    for i in range(0, len(gates), 2):
        row = ", ".join(f"[{g[0]}, {g[1]}, {g[2]}, {g[3]}, {g[4]}]" for g in gates[i:i+2])
        f.write(f"    {row},\n")
    f.write("];\n")

print(f"Wrote {OUT_PATH} ({os.path.getsize(OUT_PATH)} bytes)")

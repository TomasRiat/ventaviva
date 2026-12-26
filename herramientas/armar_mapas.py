"""Arma web/mapa/ a partir de Natural Earth (dominio público). Solo hace falta volver a correrlo para cambiar los mapas.

    python -I armar_mapas.py <carpeta con paises.geojson y regiones.geojson> <carpeta web/mapa>
"""
import json, math, re, sys, unicodedata
from collections import defaultdict
from pathlib import Path

ORI, DES = Path(sys.argv[1]), Path(sys.argv[2])


def mercator(lon, lat):
    lat = max(-80, min(82, lat))
    return math.radians(lon), -math.log(math.tan(math.pi / 4 + math.radians(lat) / 2))


def simplificar(p, tol):  # Douglas-Peucker sin recursión
    if len(p) < 5:
        return p
    ok, pila = {0, len(p) - 1}, [(0, len(p) - 1)]
    if p[0] == p[-1]:  # anillo cerrado: se parte en el punto más lejano
        k = max(range(len(p)), key=lambda i: (p[i][0] - p[0][0])**2 + (p[i][1] - p[0][1])**2)
        ok.add(k); pila = [(0, k), (k, len(p) - 1)]
    while pila:
        a, b = pila.pop()
        (x1, y1), (x2, y2) = p[a], p[b]
        dx, dy = x2 - x1, y2 - y1; L = math.hypot(dx, dy) or 1e-12
        m, k = 0, None
        for i in range(a + 1, b):
            d = abs(dy * (p[i][0] - x1) - dx * (p[i][1] - y1)) / L
            if d > m: m, k = d, i
        if m > tol: ok.add(k); pila += [(a, k), (k, b)]
    return [p[i] for i in sorted(ok)]


def area(p):
    return abs(sum(p[i][0] * p[i - 1][1] - p[i - 1][0] * p[i][1] for i in range(len(p)))) / 2


def poligonos(g):
    return [] if not g else [g["coordinates"]] if g["type"] == "Polygon" else g["coordinates"]


def camino(pols, tol, minimo):
    """[(anillos proyectados)] → path SVG, centro del polígono más grande"""
    d, mayor = [], None
    for pol in sorted(pols, key=lambda q: -area(q[0])):
        if mayor is not None and area(pol[0]) < minimo:
            continue
        mayor = mayor or pol[0]
        for an in pol:
            s = simplificar(an, tol)
            if len(s) > 3:
                d.append("M" + "L".join(f"{x:.1f} {y:.1f}" for x, y in s[:-1]) + "Z")
    xs, ys = [p[0] for p in mayor], [p[1] for p in mayor]
    return "".join(d), [round((min(xs) + max(xs)) / 2, 1), round((min(ys) + max(ys)) / 2, 1)]


EXTRA = {"CO-DC": ["distrito especial"], "BR-DF": ["federal district"], "US-DC": ["washington, district of columbia"]}  # nombres que usa Meta


def raso(s):
    return unicodedata.normalize("NFD", s or "").encode("ascii", "ignore").decode().lower().strip()


def norm(s):
    s = unicodedata.normalize("NFD", s or "").encode("ascii", "ignore").decode().lower()
    s = re.sub(r"\((state|province|region)\)", " ", s)
    s = re.sub(r"\b(province|provincia|department|departamento|region|state|estado|county|governorate|prefecture|metropolitan|metropolitana|city|of|de|del|la|the|do|da)\b", " ", s)
    return re.sub(r"[^a-z0-9]+", " ", s).strip()


def anillo(an):
    """Contorno en centésimas de grado [lon, lat, lon, lat…], sin tramos largos para que se curven con el globo."""
    an = [tuple(q[:2]) for q in an if q[1] > -89.9]  # la Antártida trae el polo como borde
    s, r = simplificar(an, .07), []
    if len(s) < 4:
        return None
    for (x1, y1), (x2, y2) in zip(s, s[1:] + s[:1]):
        n = max(1, math.ceil(math.hypot(x2 - x1, y2 - y1) / 2.5)) if abs(x2 - x1) < 180 else 1
        for i in range(n):
            q = [round((x1 + (x2 - x1) * i / n) * 100), round((y1 + (y2 - y1) * i / n) * 100)]
            if r[-2:] != q:
                r += q
    return r


# --- mundo, para el globo
mundo = {}
for f in json.loads((ORI / "paises.geojson").read_text(encoding="utf-8"))["features"]:
    p = f["properties"]; c = p["ISO_A2_EH"]
    pols = sorted(poligonos(f["geometry"]), key=lambda q: -area(q[0]))
    anillos = [r for i, pol in enumerate(pols) if i == 0 or area(pol[0]) > .02 for r in map(anillo, pol) if r]
    clave = c if c not in ("-99", "", None) and c not in mundo else "_" + p["ADM0_A3"]
    mundo[clave] = {"n": p["NAME_ES"] or p["NAME"], "r": anillos or [[round(v * 100) for q in pols[0][0] for v in q[:2]]],
                    "c": [round(p["LABEL_X"], 2), round(p["LABEL_Y"], 2)]}  # donde iría el nombre del país
(DES / "globo.json").write_text(json.dumps(mundo, ensure_ascii=False, separators=(",", ":")), encoding="utf-8")

# --- provincias, un archivo por país: entra en 700 x 700
LEJOS = {"US": {"US-AK", "US-HI"}, "CL": set(), "ES": {"ES-TF", "ES-GC"}, "PT": {"PT-20", "PT-30"}, "EC": {"EC-W"},
         "FR": {"FR-GF", "FR-GP", "FR-MQ", "FR-RE", "FR-YT"}, "NO": {"NO-21", "NO-22"}, "NZ": {"NZ-CIT"}, "ZA": set()}
paises = defaultdict(list)
for f in json.loads((ORI / "regiones.geojson").read_text(encoding="utf-8"))["features"]:
    if f["geometry"] and re.fullmatch("[A-Z]{2}", f["properties"]["iso_a2"] or ""):
        paises[f["properties"]["iso_a2"]].append(f)
total = 0
for c, fs in paises.items():
    if c == "AQ": continue
    crudo = [(f["properties"], [[[mercator(*q[:2]) for q in an] for an in pol] for pol in poligonos(f["geometry"])]) for f in fs]
    todos = [(p, pol[0]) for p, pols in crudo for pol in pols if p["iso_3166_2"] not in LEJOS.get(c, ())]
    grande = max(area(a) for _, a in todos)
    marco = [a for _, a in todos if area(a) > grande * .004] or [a for _, a in todos]  # las islitas no achican el mapa
    x0, x1 = min(q[0] for a in marco for q in a), max(q[0] for a in marco for q in a)
    y0, y1 = min(q[1] for a in marco for q in a), max(q[1] for a in marco for q in a)
    k = 680 / max(x1 - x0, y1 - y0)
    lista = []
    for p, pols in crudo:
        pp = [[[((x - x0) * k + 10, (y - y0) * k + 10) for x, y in an] for an in pol] for pol in pols]
        d, cen = camino(pp, .35, .6)
        if not d: continue
        nombres = [p.get(z) for z in ("name", "name_en", "name_es", "name_local", "woe_name", "gn_name", "gns_name")] + re.split(r"[|/]", p.get("name_alt") or "")
        if p["iso_3166_2"] == "AR-C":  # que no se confunda con la provincia
            nombres = ["Ciudad Autónoma de Buenos Aires", "Capital Federal"]; p["name_es"] = nombres[0]
        a = sorted({norm(x) for x in nombres if x} - {""} - ({"buenos aires"} if p["iso_3166_2"] == "AR-C" else set()))
        b = sorted({raso(x) for x in nombres if x} | set(EXTRA.get(p["iso_3166_2"], ())))  # nombre completo, sin recortar
        g = sorted({norm(re.sub(r"\(.*?\)", "", p[z])) for z in ("region", "geonunit") if p.get(z)} - {""})
        lista.append({"n": p.get("name_es") or p["name"] or p["admin"], "b": b, "a": a, "g": g, "d": d, "c": cen})
    s = json.dumps({"w": round((x1 - x0) * k + 20), "h": round((y1 - y0) * k + 20), "r": lista}, ensure_ascii=False, separators=(",", ":"))
    (DES / "regiones" / f"{c}.json").write_text(s, encoding="utf-8"); total += len(s)
print("mundo", len(mundo), (DES / "globo.json").stat().st_size // 1024, "KB · provincias de", len(paises), "países,", total // 1024, "KB")

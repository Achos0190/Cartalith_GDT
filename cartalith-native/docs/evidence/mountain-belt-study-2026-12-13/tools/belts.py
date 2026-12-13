"""The real belts' windows: name -> (lat0, lon0, zoom), 800 x 512 km, north up, 0.390625 km/cell (the port's 800 km
region grid), and the hand-placed belt lines (cells on that grid) the belt-scale profiles and the river crossings
are measured on: the crest or the middle of the folded belt, read off the window's own hillshade."""
REAL = {
    "zagros": (28.9, 52.8, 8),
    "valley_ridge": (40.4, -77.6, 8),
    "himalaya": (28.0, 84.6, 8),
    "alps_jura": (46.4, 8.6, 8),
    "andes_bolivia": (-19.2, -65.6, 8),
    "rockies_canada": (51.4, -116.2, 8),
}
AXES = {
    "zagros": [[(520, 300), (760, 560), (1000, 760), (1350, 900), (1750, 960), (2040, 1000)]],
    "valley_ridge": [[(560, 1280), (700, 950), (880, 700), (1100, 560), (1400, 480), (1650, 330)]],
    "himalaya": [[(0, 200), (400, 330), (800, 450), (1200, 540), (1600, 700), (2040, 760)]],
    "alps_jura": [[(560, 1290), (520, 1050), (600, 850), (760, 700), (1000, 640), (1300, 580), (1650, 500), (2040, 440)],
                  [(430, 800), (520, 560), (700, 420), (950, 330)]],
    "andes_bolivia": [[(1050, 0), (1150, 250), (1200, 500), (1230, 800), (1250, 1310)],
                      [(1380, 100), (1520, 300), (1560, 600), (1590, 900), (1620, 1300)]],
    "rockies_canada": [[(350, 0), (650, 250), (900, 500), (1100, 800), (1250, 1100), (1350, 1310)]],
}

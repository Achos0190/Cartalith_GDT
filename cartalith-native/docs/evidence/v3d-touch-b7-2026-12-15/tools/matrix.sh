#!/bin/sh
# v3g lane: the 3D probes on the fixed tree, desktop, tablet, phone (scratch copy, fix dll). One run at a time under the lock.
R=/c/cw/v3g_run.sh
O=C:/cw/v3g_out/m
$R m_light_desk 1600x900 _view3d_light_probe.tscn -- --out $O/light_desk
$R m_light_tab 1700x1000 _view3d_light_probe.tscn -- --force-touch --density=1.0 --out $O/light_tab
$R m_light_ph 432x936 _view3d_light_probe.tscn -- --force-touch --density 1.125 --out $O/light_ph
$R m_qt_desk 1600x900 _view3d_quadtree_probe.tscn -- --out $O/qt_desk
$R m_qt_tab 1700x1000 _view3d_quadtree_probe.tscn -- --force-touch --out $O/qt_tab
$R m_qt_ph 432x936 _view3d_quadtree_probe.tscn -- --force-touch --out $O/qt_ph
$R m_v3d_desk 1600x900 _view3d_probe.tscn -- --out $O/v3d_desk
$R m_v3d_tab 1700x1000 _view3d_probe.tscn -- --force-touch --out $O/v3d_tab
$R m_v3d_ph 432x936 _view3d_probe.tscn -- --force-touch --out $O/v3d_ph
$R m_terr_desk 1600x900 _view3d_terrain_probe.tscn -- --out $O/terr_desk
$R m_terr_tab 1700x1000 _view3d_terrain_probe.tscn -- --force-touch --out $O/terr_tab
$R m_terr_ph 432x936 _view3d_terrain_probe.tscn -- --force-touch --out $O/terr_ph
$R m_p3dh_ph 1600x1000 _p3dheight_probe.tscn -- --vp 1080x2340 --density 2.8125 --force-touch
echo MATRIX DONE

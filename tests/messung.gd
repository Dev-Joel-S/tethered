extends Node
## Misst, was ein Bild kostet: Rechenschritt, Zeichnen, Zeichenaufrufe. Die Hauptperson läuft dabei von selbst nach rechts.
##
## godot --path . --fixed-fps 60 --audio-driver Dummy res://tests/messung.tscn -- --szene=stadt --bei=1400 --bilder=600
## Mit --aus=Nebel,Nachbearbeitung bleiben Teile weg. So sieht man, was sie kosten.

var _szene := "stadt"
var _bei := -1.0
var _anzahl := 600
var _aus: PackedStringArray = []
var _hauptperson: Hauptperson

var _rechnen: PackedFloat64Array = []
var _zeichnen: PackedFloat64Array = []
var _ganz: PackedFloat64Array = []
var _aufrufe := 0
var _dinge := 0
var _gemessen := 0
var _uhr := 0
var _nach_zeichnen := 0
var _vor_zeichnen := 0
var _laeuft := false


func _ready() -> void:
	Spielstand.datei = ""
	for a in OS.get_cmdline_user_args():
		var teile := a.trim_prefix("--").split("=")
		if teile.size() < 2:
			continue
		match teile[0]:
			"szene": _szene = teile[1]
			"bei": _bei = float(teile[1])
			"bilder": _anzahl = int(teile[1])
			"aus": _aus = teile[1].split(",")
	seed(7)
	Spielstand.frei = _szene != "wald"
	process_priority = -1000
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	var haupt := (load("res://spiel/haupt.tscn") as PackedScene).instantiate() as Haupt
	haupt.start = _szene
	add_child(haupt)
	await get_tree().create_timer(4.0).timeout
	_hauptperson = get_tree().get_first_node_in_group("hauptperson")
	if _bei >= 0.0:
		_hauptperson.global_position = Vector2(_bei, _hauptperson.global_position.y - 4.0)
		(get_viewport().get_camera_2d() as Kamera).springen()
	for n in _aus:
		for k in haupt.find_children(n, "", true, false):
			print("ohne ", k.get_path(), " (", k.get_class(), ")")
			k.set("visible", false)
			k.process_mode = Node.PROCESS_MODE_DISABLED
	await get_tree().create_timer(1.0).timeout
	RenderingServer.frame_pre_draw.connect(func() -> void: _vor_zeichnen = Time.get_ticks_usec())
	RenderingServer.frame_post_draw.connect(_gezeichnet)
	Input.action_press("rechts")
	_laeuft = true


func _gezeichnet() -> void:
	var jetzt := Time.get_ticks_usec()
	if _laeuft and _uhr > 0:
		_zeichnen.append((jetzt - _vor_zeichnen) / 1000.0)
		_rechnen.append((_vor_zeichnen - _nach_zeichnen) / 1000.0)
		_ganz.append((jetzt - _uhr) / 1000.0)
		_aufrufe += RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME)
		_dinge += RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_OBJECTS_IN_FRAME)
		_gemessen += 1
		if _gemessen >= _anzahl:
			_laeuft = false
			_ausgeben()
	_uhr = jetzt
	_nach_zeichnen = jetzt


func _mittel(w: PackedFloat64Array) -> String:
	var s := w.duplicate()
	s.sort()
	var summe := 0.0
	for x in s:
		summe += x
	return "%5.2f (p95 %5.2f, max %5.2f)" % [summe / s.size(), s[int(s.size() * 0.95)], s[-1]]


func _ausgeben() -> void:
	Input.action_release("rechts")
	print("%-8s x=%4d  Rechnen %s  Zeichnen %s  Aufrufe %d  Dinge %d  Knoten %d" % [_szene, _hauptperson.global_position.x, _mittel(_rechnen),
			_mittel(_zeichnen), roundi(float(_aufrufe) / _gemessen), roundi(float(_dinge) / _gemessen), get_tree().get_node_count()])
	await Klang.still()
	get_tree().quit()

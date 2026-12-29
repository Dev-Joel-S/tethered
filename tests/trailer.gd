extends Node
## Spielt eine Einstellung für den Trailer und reicht die Bilder an ffmpeg weiter. Gebraucht wird es nur von
## werkzeuge/trailer.py, dort stehen auch der Schnitt und die Musik.
##
## godot --path . --fixed-fps 60 --write-movie ton.avi res://tests/trailer.tscn -- --bild=klippe --teile=0.4,3.3 --ziel=/pfad/klippe
## Das Bild holt es selbst aus dem Fenster, weil --write-movie nur 480x270 kann. Der Ton kommt aus dem Film von Godot.

## szene, ort (dort steht er), vor (so lange läuft es schon, bevor die Zeit bei 0 anfängt).
## bot spielt weiter wie im Durchlauf. tasten: [ab, bis, Taste], vor dem Anfang mit Minus.
const BILDER := {
	"morgen": {"szene": "aufbruch", "vor": 1.6, "bot": true},
	"wiese": {"szene": "aufbruch", "vor": 14.0, "bot": true},
	"wald": {"szene": "wald", "vor": 4.0, "bot": true},
	"stamm": {"szene": "wald", "vor": 32.0, "bot": true},
	"nebel": {"szene": "wald", "ort": Vector2(2560, 190), "vor": 1.5, "bot": true},
	"klippe": {"szene": "klippe", "vor": 2.0, "bot": true},
	"titel": {"szene": "titelbild", "vor": 1.5, "ohne_menue": true},
	"strasse": {"szene": "stadt", "ort": Vector2(150, 200), "vor": 1.5, "stumm": true, "tasten": [[-1.2, 20.0, "rechts"]]},
	"brunnen": {"szene": "stadt", "ort": Vector2(700, 200), "vor": 1.5, "stumm": true, "tasten": [[-1.2, 20.0, "rechts"]]},
	"nachbarin": {"szene": "stadt", "ort": Vector2(1790, 200), "vor": 6.0, "nur": "nachbarin", "antwort": "erste", "bot": true},
	"treppe": {"szene": "treppe", "ort": Vector2(2412, 200), "vor": 1.0, "stumm": true, "tasten": [[-1.0, 20.0, "rechts"], [-1.0, 1.0, "hochziehen"]]},
	"huette": {"szene": "sumpf", "ort": Vector2(2560, 190), "vor": 1.0, "bot": true},
	"floss": {"szene": "sumpf", "ort": Vector2(3560, 180), "vor": 14.0, "bot": true},
	"wuermchen": {"szene": "sumpf", "ort": Vector2(4640, 190), "vor": 12.0, "bot": true, "neugierig": true},
	"tier": {"szene": "sumpf", "ort": Vector2(7070, 180), "uhr": 0.8, "vor": 1.0, "bot": true},
	# Hier zählt die Zeit ab dem ersten Ton des Stücks, so wie in auf_dem_see.rs.
	"see": {"szene": "sumpf", "uhr": 0.8, "auf_dem_tier": true},
}

var _bild := {}
var _teile: Array[Vector2] = []
var _ziel := ""
var _groesse := Vector2i(480, 270)
var _haupt: Haupt


func _ready() -> void:
	seed(7)
	for a in OS.get_cmdline_user_args():
		var wert := a.get_slice("=", 1)
		match a.get_slice("=", 0):
			"--bild": _bild = BILDER[wert]
			"--ziel": _ziel = wert
			"--groesse": _groesse = Vector2i(int(wert.get_slice("x", 0)), int(wert.get_slice("x", 1)))
			"--teile":
				for t in wert.split(";"):
					_teile.append(Vector2(float(t.get_slice(",", 0)), float(t.get_slice(",", 1))))
	Spielstand.datei = ""
	Spielstand.frei = String(_bild["szene"]) in ["stadt", "treppe", "sumpf"]
	Spielstand.verletzung = 0.0
	# Bis gefilmt wird, muss niemand etwas malen. Das geht nur, weil das Spiel keine GPU-Partikel hat.
	RenderingServer.render_loop_enabled = false
	# Die Musik kommt erst beim Schneiden dazu, sonst springt sie an jedem Schnitt.
	AudioServer.set_bus_mute(AudioServer.get_bus_index("Musik"), true)
	_haupt = (load("res://spiel/haupt.tscn") as PackedScene).instantiate() as Haupt
	_haupt.start = _bild["szene"]
	add_child(_haupt)
	# Beim Start stellt sich das Fenster selbst ein, auf das größte ganze Vielfache, das zum Bildschirm passt.
	await get_tree().process_frame
	DisplayServer.window_set_size(_groesse)
	_drehen()


func _drehen() -> void:
	var see: AufDemSee = null
	await _aufbauen()
	if _bild.has("auf_dem_tier"):
		see = (_haupt.aktuell as Gebiet).get_node("AufDemSee") as AufDemSee
	if _bild.has("bot"):
		var bot := Bot.new()
		bot.neugierig = _bild.has("neugierig")
		bot.antwortart = String(_bild.get("antwort", "zufall"))
		add_child(bot)
	var zeit := -float(_bild.get("vor", 0.0))
	for i in _teile.size():
		while zeit < _teile[i].x - 0.05:
			zeit = await _weiter(zeit, see)
		RenderingServer.render_loop_enabled = true
		zeit = await _weiter(zeit, see)
		await RenderingServer.frame_post_draw
		var groesse := get_viewport().get_texture().get_image().get_size()
		var ffmpeg := OS.execute_with_pipe("ffmpeg", ["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s",
			"%dx%d" % [groesse.x, groesse.y], "-r", "60", "-i", "-", "-c:v", "libx264", "-preset", "ultrafast", "-crf", "6",
			"-pix_fmt", "yuv444p", "%s_%d.mkv" % [_ziel, i]])
		var rohr := ffmpeg["stdio"] as FileAccess
		print("FILM Größe %dx%d" % [groesse.x, groesse.y])
		print("FILM %d ab %d" % [i, Engine.get_process_frames()])
		for n in roundi((_teile[i].y - _teile[i].x) * 60.0):
			zeit = await _weiter(zeit, see)
			await RenderingServer.frame_post_draw
			var foto := get_viewport().get_texture().get_image()
			foto.convert(Image.FORMAT_RGB8)
			rohr.store_buffer(foto.get_data())
		rohr.close()
		while OS.is_process_running(ffmpeg["pid"]):
			OS.delay_msec(20)
		RenderingServer.render_loop_enabled = false
	print("FILM fertig")
	get_tree().quit()


func _aufbauen() -> void:
	if _bild.has("ort"):
		await get_tree().create_timer(1.2).timeout
	if _bild.has("uhr"):
		Spielstand.uhr = _bild["uhr"]
	if _bild.has("ohne_menue"):
		(_haupt.get_node("Menue") as CanvasLayer).visible = false
	for b in get_tree().get_nodes_in_group("bewohner"):
		if _bild.has("stumm") or (_bild.has("nur") and not String(b.get("gespraech")).contains(_bild["nur"])):
			b.set("gesprochen", true)
	if _bild.has("ort"):
		_stelle(_bild["ort"])
	if _bild.has("auf_dem_tier"):
		await get_tree().create_timer(3.0).timeout
		var tier := (_haupt.aktuell as Gebiet).get_node("Figuren/Alter") as Node2D
		for i in 40:
			_stelle(tier.global_position + Vector2(-8, -30))
			await get_tree().physics_frame


## Ein Bild weiter. Auf dem See gilt die Zeit, die auch das Stück hat.
func _weiter(zeit: float, see: AufDemSee) -> float:
	for t: Array in _bild.get("tasten", []):
		if zeit >= t[0] and zeit < t[1]:
			Input.action_press(t[2])
		elif Input.is_action_pressed(t[2]):
			Input.action_release(t[2])
	await get_tree().physics_frame
	return see.seit if see != null else zeit + 1.0 / Engine.physics_ticks_per_second


func _stelle(ort: Vector2) -> void:
	var er := (_haupt.aktuell as Gebiet).hauptperson
	er.global_position = ort
	er.velocity = Vector2.ZERO
	(get_viewport().get_camera_2d() as Kamera).springen()

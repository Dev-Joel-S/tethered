extends Node
## Fotografiert eine Szene an bestimmten Stellen, ohne dass jemand hinlaufen muss.
##
## godot --path . --fixed-fps 60 res://tests/foto.tscn -- --szene=neubau --bei=80,200;600,200 --bilder=/pfad
## Mit --vogel=ja hat die Hauptperson den Käfig aufgemacht, mit --frei=nein hängt sie noch am Faden.

var _szene := "stadt"
var _bei: Array[Vector2] = []
var _bilder := "/tmp"
var _warte := 1.5
var _frei := true


func _ready() -> void:
	Spielstand.datei = ""
	for a in OS.get_cmdline_user_args():
		var teile := a.trim_prefix("--").split("=")
		if teile.size() < 2:
			continue
		match teile[0]:
			"szene": _szene = teile[1]
			"bilder": _bilder = teile[1]
			"warte": _warte = float(teile[1])
			"saat": seed(int(teile[1]))
			"frei": _frei = teile[1] == "ja"
			"vogel": Spielstand.vogel_frei = teile[1] == "ja"
			"bei":
				for paar in teile[1].split(";"):
					_bei.append(Vector2(float(paar.get_slice(",", 0)), float(paar.get_slice(",", 1))))
	Spielstand.frei = _frei
	var haupt := (load("res://spiel/haupt.tscn") as PackedScene).instantiate() as Haupt
	haupt.start = _szene
	add_child(haupt)
	_knipsen()


func _knipsen() -> void:
	RenderingServer.render_loop_enabled = false
	await get_tree().create_timer(4.0).timeout
	for i in maxi(_bei.size(), 1):
		if not _bei.is_empty():
			var hauptperson := get_tree().get_first_node_in_group("hauptperson") as Hauptperson
			hauptperson.global_position = _bei[i]
			hauptperson.velocity = Vector2.ZERO
			(get_viewport().get_camera_2d() as Kamera).springen()
		await get_tree().create_timer(_warte).timeout
		RenderingServer.render_loop_enabled = true
		await RenderingServer.frame_post_draw
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("%s/foto_%02d.png" % [_bilder, i])
		RenderingServer.render_loop_enabled = false
	get_tree().quit()

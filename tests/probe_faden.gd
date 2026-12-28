extends Node
## Lässt den Faden schwingen, straffen und reißen, misst Zeit und macht auf Wunsch Bilder (--bilder=...).

var _bilder := ""


func _ready() -> void:
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--bilder="):
			_bilder = a.trim_prefix("--bilder=")
	var raum: Node2D = (load("res://tests/testraum_faden.tscn") as PackedScene).instantiate()
	add_child(raum)
	var hauptperson: Hauptperson = raum.get_node("Hauptperson")
	var f := hauptperson.faden
	await _warte(1.0)
	await _foto("1_locker")
	Input.action_press("rechts")
	await _warte(1.4)
	await _foto("2_laufen")
	Input.action_release("rechts")
	f.spannung = 1.0
	await _warte(1.2)
	await _foto("3_straff")
	var gemeldet := [false]
	f.riss_passiert.connect(func(_p: Vector2) -> void: gemeldet[0] = true)
	f.reissen()
	await _warte(0.12)
	await _foto("4_riss")
	await _warte(0.5)
	await _foto("5_danach")
	await _warte(2.0)
	await _foto("6_ruhe")
	if not gemeldet[0]:
		printerr("FEHLER: Riss wurde nicht gemeldet")
	for p in f.punkte():
		if not p.is_finite():
			printerr("FEHLER: Faden ist instabil")
			break
	raum.call("mehr_faeden", 20)
	await _warte(0.5)
	var start := Time.get_ticks_usec()
	var kinder := raum.get_children().filter(func(k: Node) -> bool: return k is Faden)
	for i in 60:
		for k: Faden in kinder:
			k.schritt(1.0 / 60.0)
	print("20 Fäden: %.2f ms je Bild" % ((Time.get_ticks_usec() - start) / 60000.0))
	await _foto("7_viele")
	get_tree().quit()


func _warte(s: float) -> void:
	await get_tree().create_timer(s).timeout


func _foto(n: String) -> void:
	if _bilder.is_empty():
		return
	await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_png("%s/%s.png" % [_bilder, n])

extends Node
## Spielt das Spiel mit dem Bot durch und macht auf Wunsch Bildschirmfotos.
##
## godot --path . res://tests/durchlauf.tscn --fixed-fps 60 -- --start=wald --bis=ende --bilder=/pfad --abstand=2
## Mit --geraet=wasd, pfeile, kreuz oder stick drückt der Bot echte Tasten und Knöpfe.
## Mit --bummeln=ja läuft er in der Stadt planlos herum, --max begrenzt dann die Sekunden.

var _start := ""
var _bis := ""
var _bilder := ""
var _abstand := 2.0
var _hoechstens := 1200.0
var _antwort := "zufall"
var _geraet := ""
var _bummelt := false
var _raum := ""
var _lag := false
var _er_da := false
var _auftritte := 0
var _stoerungen: Array[String] = []
## Was es in der Stadt zu entdecken gibt und der Bot noch nicht gefunden hat.
var _uebrig: Array[String] = []

var _haupt: Haupt
var _bot: Bot
var _zeit := 0.0
var _von := INF
var _weit := -INF
var _letztes_bild := -99.0
var _nummer := 0
var _letzte_szene := ""


func _ready() -> void:
	for a in OS.get_cmdline_user_args():
		var teile := a.trim_prefix("--").split("=")
		if teile.size() < 2:
			continue
		match teile[0]:
			"start": _start = teile[1]
			"bis": _bis = teile[1]
			"bilder": _bilder = teile[1]
			"ab": _letztes_bild = float(teile[1]) - _abstand
			"abstand": _abstand = float(teile[1])
			"max": _hoechstens = float(teile[1])
			"antwort": _antwort = teile[1]
			"geraet": _geraet = teile[1]
			"bummeln": _bummelt = teile[1] == "ja"
			"raum": _raum = teile[1]
			"saat": seed(int(teile[1]))
	_haupt = (load("res://spiel/haupt.tscn") as PackedScene).instantiate()
	if not _start.is_empty():
		_haupt.start = _start
	if _start in ["aufprall", "leere", "verfall", "haeuser", "stadt", "treppe"]:
		Spielstand.frei = true
		Spielstand.verletzung = {"verfall": 0.75, "haeuser": 0.45, "stadt": 0.1}.get(_start, 1.0)
	_bot = Bot.new()
	_bot.antwortart = _antwort
	_bot.geraet = _geraet
	_bot.bummelt = _bummelt
	if _raum.is_empty():
		add_child(_haupt)
	else:
		# Ein Testraum statt des Spiels
		_haupt.aktueller_name = "raum"
		add_child((load(_raum) as PackedScene).instantiate())
	add_child(_bot)


func _process(delta: float) -> void:
	_zeit += delta
	if _haupt.aktueller_name != _letzte_szene:
		if _letzte_szene == "haeuser" and _auftritte != 1 and _haupt.aktueller_name == "stadt":
			print("FEHLER: Der Verrückte war nicht genau einmal da")
			_ende(1)
			return
		if _letzte_szene == "stadt" and _haupt.aktueller_name == "ende" and _stoerungen != (["fenster", "stillstand", "takt"] as Array[String]):
			print("FEHLER: Störungen unvollständig: ", _stoerungen)
			_ende(1)
			return
		if _letzte_szene == "stadt" and _haupt.aktueller_name == "ende" and not _uebrig.is_empty() and not _bummelt:
			print("FEHLER: nicht entdeckt: ", _uebrig)
			_ende(1)
			return
		_letzte_szene = _haupt.aktueller_name
		if _letzte_szene in ["stadt", "treppe"]:
			(_haupt.aktuell.get_node("Stoerungen") as Stoerungen).passiert.connect(_bei_stoerung)
			_uebrig.clear()
			for n in get_tree().get_nodes_in_group("entdeckung"):
				var k := n as Kleinigkeit
				if k != null:
					_uebrig.append(String(k.name))
					k.bemerkt.connect(_bei_entdeckung.bind(String(k.name)))
		print("[%6.1f s] Szene: %s" % [_zeit, _letzte_szene])
		if _letzte_szene == _bis:
			_ende(0)
			return
	var held := get_tree().get_first_node_in_group("held") as Held
	if held != null and (held.zustand == Held.GESTOSSEN) != _lag:
		_lag = not _lag
		if _lag:
			print("[%6.1f s] Held umgestoßen bei x=%.0f" % [_zeit, held.global_position.x])
	if (get_tree().get_first_node_in_group("verrueckter") != null) != _er_da:
		_er_da = not _er_da
		_auftritte += 1 if _er_da else 0
		print("[%6.1f s] Der Verrückte %s, Held bei x=%.0f" % [_zeit, "ist da" if _er_da else "ist weg", held.global_position.x if held != null else 0.0])
	if _bis.is_valid_float() and held != null and held.global_position.x >= float(_bis):
		print("[%6.1f s] Ziel erreicht bei x=%.0f" % [_zeit, held.global_position.x])
		_ende(0)
		return
	# Nur kurz vor einem Bild wird gezeichnet, das spart viel Zeit.
	# Braucht --fixed-fps und fällt weg, falls das Spiel je GPU-Partikel bekommt.
	if not _bilder.is_empty():
		RenderingServer.render_loop_enabled = _zeit - _letztes_bild >= _abstand - 0.1
	if not _bilder.is_empty() and _zeit - _letztes_bild >= _abstand:
		_letztes_bild = _zeit
		_foto(held)
	if _bummelt and _letzte_szene == "stadt" and held != null:
		_von = minf(_von, held.global_position.x)
		_weit = maxf(_weit, held.global_position.x)
		if held.global_position.y > 215.0:
			print("FEHLER: Der Held ist aus der Straße gefallen: ", held.global_position)
			_ende(1)
			return
		if _zeit > _hoechstens:
			print("[%6.1f s] Genug gebummelt, x von %.0f bis %.0f, noch nicht entdeckt: %s" % [_zeit, _von, _weit, _uebrig])
			_ende(0)
			return
	if _zeit > _hoechstens:
		print("[%6.1f s] ABBRUCH in %s, Held: %s" % [_zeit, _letzte_szene, held.global_position if held != null else Vector2.ZERO])
		_ende(1)


func _bei_stoerung(welche: String) -> void:
	_stoerungen.append(welche)
	var held := get_tree().get_first_node_in_group("held") as Held
	print("[%6.1f s] Störung: %s, Held bei x=%.0f" % [_zeit, welche, held.global_position.x])


func _bei_entdeckung(welche: String) -> void:
	if welche in _uebrig:
		_uebrig.erase(welche)
		var held := get_tree().get_first_node_in_group("held") as Held
		print("[%6.1f s] Entdeckt: %s, Held bei x=%.0f, noch %d" % [_zeit, welche, held.global_position.x, _uebrig.size()])


func _foto(held: Held) -> void:
	await RenderingServer.frame_post_draw
	var bild := get_viewport().get_texture().get_image()
	var wo := "%s_%04d" % [_haupt.aktueller_name, int(held.global_position.x) if held != null else 0]
	bild.save_png("%s/%03d_%s.png" % [_bilder, _nummer, wo])
	_nummer += 1


func _ende(wert: int) -> void:
	set_process(false)
	RenderingServer.render_loop_enabled = true
	_bot.aktiv = false
	_bot.alles_los()
	if not _haupt.is_inside_tree():
		_haupt.free()
	await Klang.still()
	get_tree().quit(wert)

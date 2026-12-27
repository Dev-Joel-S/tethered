extends Node
## Spielt Töne nach Dateinamen aus assets/sounds/.
## Zum Austauschen legst du eine Datei mit gleichem Namen hin (.ogg, .wav oder .mp3).
## Dateien, die auf "_schleife" enden, laufen endlos.

const ORDNER := "res://assets/sounds/"
const ENDUNGEN: Array[String] = [".ogg", ".wav", ".mp3"]
const STIMMEN := 12

var _speicher: Dictionary = {}
var _stimmen: Array[AudioStreamPlayer] = []
var _naechste := 0
var _umgebung: Array[AudioStreamPlayer] = []
var _umgebung_aktiv := 0
var _umgebung_name := ""
var _blenden: Array[Tween] = [null, null]


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	for i in STIMMEN:
		_stimmen.append(_spieler(&"Effekte"))
	for i in 2:
		_umgebung.append(_spieler(&"Umgebung"))


func _spieler(bus: StringName) -> AudioStreamPlayer:
	var s := AudioStreamPlayer.new()
	s.bus = bus
	add_child(s)
	return s


func hole(tonname: String) -> AudioStream:
	if _speicher.has(tonname):
		return _speicher[tonname]
	var ton: AudioStream = null
	for endung in ENDUNGEN:
		var pfad := ORDNER + tonname + endung
		if ResourceLoader.exists(pfad):
			ton = load(pfad)
			break
	if ton == null:
		push_warning("Ton fehlt: " + tonname)
	elif tonname.ends_with("_schleife"):
		if ton is AudioStreamWAV:
			var wav := ton as AudioStreamWAV
			wav.loop_mode = AudioStreamWAV.LOOP_FORWARD
			wav.loop_begin = 0
			wav.loop_end = int(wav.get_length() * wav.mix_rate)
		elif ton is AudioStreamOggVorbis:
			(ton as AudioStreamOggVorbis).loop = true
		elif ton is AudioStreamMP3:
			(ton as AudioStreamMP3).loop = true
	_speicher[tonname] = ton
	return ton


## Einmaliger Ton. streuung verändert die Tonhöhe leicht, damit Schritte nicht gleich klingen.
func spiele(tonname: String, lautstaerke_db := 0.0, hoehe := 1.0, streuung := 0.0) -> AudioStreamPlayer:
	var ton := hole(tonname)
	if ton == null:
		return null
	var s := _stimmen[_naechste]
	_naechste = (_naechste + 1) % STIMMEN
	s.stream = ton
	s.volume_db = lautstaerke_db
	s.pitch_scale = maxf(0.05, hoehe * (1.0 + randf_range(-streuung, streuung)))
	s.play()
	return s


## Ton an einer Stelle der Welt: leiser, je weiter sie vom Bild weg ist, und still ab reichweite.
func spiele_bei(ort: Node2D, tonname: String, lautstaerke_db: float, reichweite: float, streuung := 0.0) -> void:
	var kamera := ort.get_viewport().get_camera_2d()
	if kamera == null:
		return
	var weg := absf(ort.global_position.x - kamera.global_position.x) / reichweite
	if weg < 1.0:
		spiele(tonname, lautstaerke_db - 18.0 * weg * weg, 1.0, streuung)


## Blendet zur neuen Umgebung über. Leerer Name blendet nur aus.
func umgebung(tonname: String, dauer := 2.0, lautstaerke_db := 0.0) -> void:
	if tonname == _umgebung_name:
		_blende(_umgebung_aktiv, lautstaerke_db, dauer, false)
		return
	_umgebung_name = tonname
	_blende(_umgebung_aktiv, -60.0, dauer, true)
	_umgebung_aktiv = 1 - _umgebung_aktiv
	var neu := _umgebung[_umgebung_aktiv]
	if tonname.is_empty():
		return
	neu.stream = hole(tonname)
	neu.volume_db = -60.0
	neu.play()
	_blende(_umgebung_aktiv, lautstaerke_db, dauer, false)


func _blende(nummer: int, ziel_db: float, dauer: float, danach_aus: bool) -> void:
	if _blenden[nummer] != null:
		_blenden[nummer].kill()
	var s := _umgebung[nummer]
	if dauer <= 0.0:
		s.volume_db = ziel_db
		if danach_aus:
			s.stop()
		return
	var t := create_tween()
	_blenden[nummer] = t
	t.tween_property(s, "volume_db", ziel_db, dauer)
	if danach_aus:
		t.tween_callback(s.stop)


## Alles aus und Dateien loslassen, vor dem Beenden.
func still() -> void:
	for t in _blenden:
		if t != null:
			t.kill()
	for s: AudioStreamPlayer in _stimmen + _umgebung:
		s.stop()
		s.stream = null
	get_tree().call_group("tonquelle", "still")
	_umgebung_name = ""
	_speicher.clear()
	# Der Tonfaden braucht einen Moment, bis er alles losgelassen hat.
	for i in 8:
		OS.delay_msec(15)
		await get_tree().process_frame

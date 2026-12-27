class_name Held
extends CharacterBody2D
## Der Held. Läuft, springt, duckt sich, hängt an Kanten und zieht sich hoch.

signal gelandet
signal aufgestanden

enum Zustand { FREI, HAENGT, ZIEHT_HOCH, GESTOSSEN, GEFUEHRT }

const TEMPO := 78.0
const BESCHLEUNIGUNG := 430.0
const BREMSE := 620.0
const LUFTKONTROLLE := 0.7
const SPRUNG := 204.0
const FALLEN_MAX := 330.0
const DUCK_TEMPO := 0.45
const NACHSICHT := 0.1        ## So lange darf man nach der Kante noch springen.
const VORLAUF := 0.12         ## So früh darf man vor der Landung schon drücken.
const STEH_HOEHE := 28.0
const DUCK_HOEHE := 16.0
const HOCHZIEH_ZEIT := 0.55

## Nimmt der Held Eingaben an?
@export var steuerbar := true
## 0 = leichtfüßig, 1 = so zäh wie am Ende des Waldes.
@export_range(0.0, 1.0) var zaehigkeit := 0.0
@export var schritt_ton := "schritt_erde"
## Die Spannung des Fadens bestimmt die Zähigkeit.
@export var faden_bremst := false

## Läuft ohne Eingabe in diese Richtung (-1 bis 1), zum Beispiel beim Gebietswechsel.
var automatik := 0.0
## Solange Antworten offen sind, gehören Springen und Ducken dem Gespräch.
var auswahl_offen := false
var zustand := Zustand.FREI
var blick := 1.0
var geduckt := false
## Schiebt gerade etwas vor sich her.
var schiebt := false

var _luftzeit := 0.0
var _sprungwunsch := 0.0
var _war_am_boden := true
var _kante := Vector2.ZERO
var _haenge_sperre := 0.0
var _zugzeit := 0.0
var _zug_start := Vector2.ZERO
var _abstand_zur_last := 0.0

@onready var koerper: Koerper = $Koerper
@onready var form: CollisionShape2D = $Form
@onready var kopfpunkt: Marker2D = $Kopf
@onready var faden: Faden = $Kopf/Faden
@onready var _schwerkraft: float = ProjectSettings.get_setting("physics/2d/default_gravity")


func _ready() -> void:
	koerper.frame_changed.connect(_bei_bildwechsel)
	form.shape = form.shape.duplicate()
	if Spielstand.frei:
		faden.queue_free()
		faden = null


func _physics_process(delta: float) -> void:
	if faden_bremst and faden != null:
		zaehigkeit = faden.spannung
	match zustand:
		Zustand.FREI:
			_bewegen(delta)
		Zustand.HAENGT:
			_haengen()
		Zustand.ZIEHT_HOCH:
			_hochziehen(delta)
		Zustand.GESTOSSEN:
			_gestossen(delta)
	if steuerbar or automatik != 0.0:
		Spielstand.heilen(delta)
	koerper.flip_h = blick < 0.0
	kopfpunkt.position = koerper.position + koerper.kopf()


# ------------------------------------------------------------ Laufen, Springen

func _eingabe_x() -> float:
	if automatik != 0.0:
		return automatik
	if not steuerbar:
		return 0.0
	var x := Input.get_axis("links", "rechts")
	return 0.0 if absf(x) < 0.2 else clampf(x * 1.2, -1.0, 1.0)


func _tempo() -> float:
	var t := TEMPO * lerpf(1.0, 0.6, zaehigkeit)
	var v := Spielstand.verletzung
	if v > 0.0:
		t *= lerpf(1.0, 0.56, v)
		# Das verletzte Bein trägt kaum: Der Schritt stockt.
		if is_on_floor() and koerper.animation.begins_with("humpeln"):
			var takt := cos(TAU * (koerper.frame + koerper.frame_progress) / 8.0)
			t *= 1.0 + 0.45 * v * takt
	return t


func _bewegen(delta: float) -> void:
	var x := _eingabe_x()
	var am_boden := is_on_floor()
	var frei_waehlbar := steuerbar and automatik == 0.0 and not auswahl_offen

	_luftzeit = 0.0 if am_boden else _luftzeit + delta
	_haenge_sperre = maxf(0.0, _haenge_sperre - delta)
	_sprungwunsch = maxf(0.0, _sprungwunsch - delta)
	if frei_waehlbar and Input.is_action_just_pressed("springen"):
		_sprungwunsch = VORLAUF

	var will_ducken := frei_waehlbar and am_boden and Input.is_action_pressed("ducken")
	if will_ducken != geduckt and (will_ducken or _platz_zum_stehen()):
		_ducken(will_ducken)

	var ziel := x * _tempo() * (DUCK_TEMPO if geduckt else 1.0)
	var last := _schiebbar_vor(x) if am_boden and not geduckt else null
	if last != null:
		ziel = clampf(ziel, -last.tempo, last.tempo)
	var kraft := BESCHLEUNIGUNG if absf(ziel) > 1.0 else BREMSE
	kraft *= lerpf(1.0, 0.42, zaehigkeit)
	if not am_boden:
		kraft *= LUFTKONTROLLE
	velocity.x = move_toward(velocity.x, ziel, kraft * delta)
	velocity.y = minf(velocity.y + _schwerkraft * delta, FALLEN_MAX)

	if _sprungwunsch > 0.0 and _luftzeit < NACHSICHT and not geduckt:
		velocity.y = -SPRUNG * lerpf(1.0, 0.86, zaehigkeit) * lerpf(1.0, 0.86, Spielstand.verletzung)
		_sprungwunsch = 0.0
		_luftzeit = NACHSICHT
		Klang.spiele("sprung", -12.0, 1.0, 0.08)
	elif velocity.y < -40.0 and frei_waehlbar and not Input.is_action_pressed("springen"):
		velocity.y += _schwerkraft * 0.9 * delta   # kurzer Druck, kleiner Sprung

	schiebt = last != null and velocity.x * x > 0.0
	if schiebt:
		# Erst die kleine Lücke schließen, dann geht beides gleich schnell.
		last.schiebe(signf(x) * maxf(0.0, absf(velocity.x) * delta - maxf(0.0, _abstand_zur_last - 0.5)))

	var fall := velocity.y
	move_and_slide()
	if is_on_floor() and not _war_am_boden and fall > 60.0:
		Klang.spiele("landung", lerpf(-16.0, -5.0, clampf(fall / FALLEN_MAX, 0.0, 1.0)), 1.0, 0.08)
		gelandet.emit()
	_war_am_boden = is_on_floor()

	if absf(x) > 0.1:
		blick = signf(x)
	if not is_on_floor() and velocity.y > -70.0 and _haenge_sperre == 0.0 and frei_waehlbar:
		_kante_suchen()
	if zustand == Zustand.FREI:
		_bild_waehlen()


## Was direkt vor ihm steht und sich in diese Richtung noch schieben lässt.
func _schiebbar_vor(x: float) -> Schiebbar:
	if absf(x) < 0.1:
		return null
	var d := signf(x)
	var treffer := _strahl(Vector2(0, -8), Vector2(d * 8.0, -8))
	if treffer.is_empty() or not treffer["collider"] is Schiebbar:
		return null
	_abstand_zur_last = absf((treffer["position"] as Vector2).x - global_position.x) - 4.0
	var last := treffer["collider"] as Schiebbar
	return last if last.frei(d) else null


func _bild_waehlen() -> void:
	var v := absf(velocity.x)
	if not is_on_floor() and _luftzeit > 0.06:
		koerper.zeige(&"sprung" if velocity.y < 20.0 else &"fall")
	elif geduckt:
		if v > 6.0:
			koerper.zeige(&"schleichen", v / 34.0)
		else:
			koerper.zeige(&"ducken")
	elif schiebt:
		koerper.zeige(&"schieben", clampf(v / 30.0, 0.4, 1.2))
	elif v > 7.0:
		if Spielstand.verletzung > 0.55:
			koerper.zeige(&"humpeln", clampf(v / 44.0, 0.5, 1.3))
		elif Spielstand.verletzung > 0.12:
			koerper.zeige(&"humpeln_leicht", clampf(v / 58.0, 0.5, 1.3))
		elif zaehigkeit > 0.4:
			koerper.zeige(&"laufen_schwer", clampf(v / 72.0, 0.35, 1.2))
		else:
			koerper.zeige(&"laufen", clampf(v / 72.0, 0.35, 1.2))
	else:
		koerper.zeige(&"stehen_verletzt" if Spielstand.verletzung > 0.3 else &"stehen")


func _ducken(an: bool) -> void:
	geduckt = an
	var h := DUCK_HOEHE if an else STEH_HOEHE
	(form.shape as RectangleShape2D).size.y = h
	form.position.y = -h / 2.0


func _platz_zum_stehen() -> bool:
	var frage := PhysicsShapeQueryParameters2D.new()
	var kasten := RectangleShape2D.new()
	kasten.size = Vector2(8.0, STEH_HOEHE - 3.0)
	frage.shape = kasten
	frage.transform = Transform2D(0.0, global_position + Vector2(0.0, -STEH_HOEHE / 2.0 - 0.5))
	frage.collision_mask = collision_mask
	frage.exclude = [get_rid()]
	return get_world_2d().direct_space_state.intersect_shape(frage, 1).is_empty()


# ------------------------------------------------------------ Kanten

func _strahl(von: Vector2, nach: Vector2) -> Dictionary:
	var frage := PhysicsRayQueryParameters2D.create(global_position + von, global_position + nach, collision_mask, [get_rid()])
	return get_world_2d().direct_space_state.intersect_ray(frage)


func _kante_suchen() -> void:
	var d := blick
	var wand := _strahl(Vector2(0, -22), Vector2(d * 9.0, -22))
	if wand.is_empty() or absf((wand["normal"] as Vector2).x) < 0.8:
		return
	if not _strahl(Vector2(0, -37), Vector2(d * 11.0, -37)).is_empty():
		return
	var oben := _strahl(Vector2(d * 8.0, -37), Vector2(d * 8.0, -22))
	if oben.is_empty():
		return
	haengen_an(Vector2((wand["position"] as Vector2).x, (oben["position"] as Vector2).y), d)


## Hängt den Helden an eine Kante (Weltkoordinaten der Ecke).
func haengen_an(kante: Vector2, richtung: float) -> void:
	_kante = kante
	blick = richtung
	velocity = Vector2.ZERO
	zustand = Zustand.HAENGT
	if geduckt:
		_ducken(false)
	koerper.zeige(&"haengen")
	global_position = kante - Vector2(richtung * 2.0, 0.0) - koerper.blatt.punkt("hand", &"haengen", 0, richtung < 0.0)
	Klang.spiele("greifen", -8.0, 1.0, 0.1)


func _haengen() -> void:
	velocity = Vector2.ZERO
	koerper.zeige(&"haengen")
	if not steuerbar:
		return
	if Input.is_action_just_pressed("ducken"):
		zustand = Zustand.FREI
		_haenge_sperre = 0.35
	elif Input.is_action_pressed("hochziehen") or Input.is_action_just_pressed("springen"):
		zustand = Zustand.ZIEHT_HOCH
		_zugzeit = 0.0
		_zug_start = global_position
		koerper.spiele_neu(&"hochziehen", 1.0 / lerpf(1.0, 1.7, zaehigkeit))
		Klang.spiele("sprung", -16.0, 0.8, 0.08)


func _hochziehen(delta: float) -> void:
	_zugzeit += delta / lerpf(HOCHZIEH_ZEIT, HOCHZIEH_ZEIT * 1.7, zaehigkeit)
	var ziel := _kante + Vector2(blick * 7.0, 0.0)
	var hoch := smoothstep(0.0, 0.65, _zugzeit)
	var vor := smoothstep(0.35, 1.0, _zugzeit)
	global_position = Vector2(lerpf(_zug_start.x, ziel.x, vor), lerpf(_zug_start.y, ziel.y, hoch))
	if _zugzeit >= 1.0:
		global_position = ziel
		zustand = Zustand.FREI
		_war_am_boden = true
		_sprungwunsch = 0.0


# ------------------------------------------------------------ Von außen gesteuert

## Dort setzt die Sprechblase an.
func sprechpunkt() -> Vector2:
	return global_position + Vector2(0.0, -34.0)


## Übergibt den Helden an eine Szene. Position und Bild bestimmt dann die Szene.
func fuehren() -> void:
	zustand = Zustand.GEFUEHRT
	velocity = Vector2.ZERO
	automatik = 0.0
	if geduckt:
		_ducken(false)


func freigeben() -> void:
	zustand = Zustand.FREI
	velocity = Vector2.ZERO
	_war_am_boden = true


## Der Held wird umgestoßen, bleibt kurz liegen und rappelt sich auf.
func stossen(richtung: float, wucht := 130.0) -> void:
	if zustand == Zustand.GESTOSSEN or zustand == Zustand.GEFUEHRT:
		return
	if geduckt:
		_ducken(false)
	zustand = Zustand.GESTOSSEN
	blick = -signf(richtung)
	velocity = Vector2(signf(richtung) * wucht, -95.0)
	koerper.spiele_neu(&"gestossen")
	Klang.spiele("stoss", -2.0)
	await create_tween().tween_interval(1.5).finished
	koerper.spiele_neu(&"hochkommen")
	await koerper.animation_finished
	freigeben()
	aufgestanden.emit()


func _gestossen(delta: float) -> void:
	velocity.x = move_toward(velocity.x, 0.0, 170.0 * delta)
	velocity.y = minf(velocity.y + _schwerkraft * delta, FALLEN_MAX)
	move_and_slide()


func _bei_bildwechsel() -> void:
	if not is_on_floor() or zustand != Zustand.FREI:
		return
	var a := koerper.animation
	var f := koerper.frame
	if a in [&"laufen", &"laufen_schwer", &"humpeln", &"humpeln_leicht", &"schieben"] and (f == 3 or f == 7):
		var laut := -13.0
		var hoehe := lerpf(1.0, 0.78, zaehigkeit)
		if a.begins_with("humpeln") and f == 3:
			laut -= 7.0 * Spielstand.verletzung
			hoehe *= 0.85
		Klang.spiele(schritt_ton, laut + 3.0 * zaehigkeit, hoehe, 0.12)
	elif a == &"schleichen" and f % 3 == 0:
		Klang.spiele(schritt_ton, -21.0, 1.1, 0.12)

extends Gebiet
## Der Wald. Je weiter der Held läuft, desto straffer der Faden, desto zäher der Schritt.

## Ab hier wird es zäher und neblig, bis zur Klippe.
@export var zaeh_ab := 520.0
@export var zaeh_bis := 3250.0

## "klippe" setzt den Helden kurz davor, nur für Testsprünge.
var einstieg := ""

@onready var klippe: Klippe = $Welt/Klippe
@onready var _nebel: Array[Nebel] = [$Hintergrund/NebelFern, $Hintergrund/NebelMitte, $Hintergrund/NebelNah, $Vordergrund/NebelVorn]

var _anfang: Array[float] = []
var _glocke := 0.0
var _wind_an := false


func _bereit() -> void:
	held.faden_bremst = true
	klippe.abgestuerzt.connect(func() -> void: weiter.emit("sturz", Color(0.02, 0.025, 0.035), 0.22, 0.25))
	for n in _nebel:
		_anfang.append(n.dichte)
	if einstieg == "klippe":
		held.global_position = Vector2(3170, 200)
		$Figuren/Katze.queue_free()
		kamera.springen()
	_weg_wirkt()


func _physics_process(delta: float) -> void:
	super(delta)
	if held.global_position.x < 8.0:
		held.global_position.x = 8.0
	_weg_wirkt()
	# Die Katze ist im Nebel verschwunden, nur ihr Glöckchen ist noch zu hören.
	if held.global_position.x > 3080.0 and klippe.lage == Klippe.Lage.RUHE:
		_glocke -= delta
		if _glocke <= 0.0:
			_glocke = randf_range(1.8, 3.0)
			Klang.spiele("gloeckchen", -20.0, 0.95, 0.04)
		if not _wind_an:
			_wind_an = true
			Klang.umgebung("klippe_schleife", 5.0, -5.0)


func _weg_wirkt() -> void:
	var t := smoothstep(zaeh_ab, zaeh_bis, held.global_position.x)
	held.faden.spannung = t
	var ziel: Array[float] = [0.95, 0.85, 0.8, 0.62]
	# Vor der Klippe endet das Dickicht im Vordergrund.
	($Vordergrund/Vorn as Ebene).modulate.a = 1.0 - smoothstep(2850.0, 3150.0, held.global_position.x)
	for i in _nebel.size():
		_nebel[i].dichte = lerpf(_anfang[i], ziel[i], t)

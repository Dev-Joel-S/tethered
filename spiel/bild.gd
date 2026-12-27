extends Node
## Zeichnet das Bild feiner, als das Pixelraster ist. Das Spiel rechnet überall mit 480x270, und
## Figuren und Häuser behalten ihre Pixel. Nur der Faden wird so schmaler als ein Spielpixel.

const GRUND := Vector2i(480, 270)

var feinheit := 1


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS


## Godot setzt die Fläche bei jeder Fensteränderung zurück, deshalb wird sie laufend gesetzt.
## Ohne Änderung kostet das nichts.
func _process(_delta: float) -> void:
	feinheit = _teiler()
	var flaeche := get_window().get_viewport_rid()
	RenderingServer.viewport_set_size(flaeche, GRUND.x * feinheit, GRUND.y * feinheit)
	RenderingServer.viewport_set_global_canvas_transform(flaeche, Transform2D.IDENTITY.scaled(Vector2.ONE * feinheit))


## Der kleinste Teiler der Vergrößerung. So bleibt sie ganzzahlig, und die Grafikkarte hat wenig
## zu tun: Bei 1920x1080 sind es 960x540 Punkte.
func _teiler() -> int:
	var fenster := DisplayServer.window_get_size()
	var stufe := mini(fenster.x / GRUND.x, fenster.y / GRUND.y)
	for t in range(2, stufe + 1):
		if stufe % t == 0:
			return t
	return 1

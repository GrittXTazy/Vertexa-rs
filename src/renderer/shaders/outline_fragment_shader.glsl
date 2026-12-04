uniform vec4 outline_color : source_color; // Color of the outline
uniform float fade_start : hint_range(0.0, 100.0) = 10.0; // Distance at which fading starts
uniform float fade_end : hint_range(0.0, 100.0) = 30.0; // Distance at which outline becomes invisible

void fragment() {
	// Get the distance from the camera
	float dist = length(VERTEX);

	// Compute fade factor based on distance
	float fade = clamp(1.0 - (dist - fade_start) / (fade_end - fade_start), 0.0, 1.0);

	// Apply fade effect
	ALBEDO = outline_color.rgb;
	ALPHA = outline_color.a * fade; // Multiply alpha by fade factor
}
#version 150
in vec4 vertex_color = (1.0, 0.0, 0.0, 1.0);
out vec4 color;

void main()
{
  color = vertex_color;
}
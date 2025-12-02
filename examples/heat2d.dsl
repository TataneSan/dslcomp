sim Heat2D {
  dim = 2
  dt = 0.001
  steps = 1000
}

grid G {
  size = (512, 512)
  spacing = (dx, dy)
}

field T: field<f32, 2> on G
field T_next: field<f32, 2> on G
const alpha: f32 = 0.01

step evolve {
  T_next[x, y] = T[x, y] + dt * alpha * laplacian(T)[x, y]
}

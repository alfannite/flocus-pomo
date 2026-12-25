// Riak air di permukaan kaca. WebGL hanya menggambar selama masih ada riak.

const LIFE = 1.7;
const MAX = 4;

const VERT = `attribute vec2 p; void main() { gl_Position = vec4(p, 0., 1.); }`;
const FRAG = `
precision highp float;
uniform vec2 size;
uniform vec4 drops[${MAX}]; // x, y, umur (detik), kekuatan

float height(vec2 p) {
  float h = 0.;
  for (int i = 0; i < ${MAX}; i++) {
    vec4 d = drops[i];
    if (d.w <= 0.) continue;
    float front = d.z * 260.;
    float x = distance(p, d.xy) - front;
    float fade = pow(max(0., 1. - d.z / ${LIFE.toFixed(1)}), 1.6);
    h += d.w * fade * sin(x * .16) * exp(-x * x / 900.);
  }
  return h;
}

void main() {
  vec2 p = vec2(gl_FragCoord.x, size.y - gl_FragCoord.y);
  float h = height(p);
  vec2 slope = vec2(height(p + vec2(1., 0.)) - h, height(p + vec2(0., 1.)) - h);
  // Cahaya dari kiri atas: lereng yang menghadapnya terang, sebaliknya gelap.
  float light = dot(slope, normalize(vec2(-1., -1.5))) * 4.;
  float a = light > 0. ? min(light, .7) : min(-light * .35, .2);
  gl_FragColor = vec4(vec3(light > 0. ? a : 0.), a);
}`;

export function createRipple(canvas) {
  const gl = canvas.getContext("webgl", { premultipliedAlpha: true, antialias: false });
  if (!gl) return () => {};

  const program = gl.createProgram();
  for (const [type, src] of [[gl.VERTEX_SHADER, VERT], [gl.FRAGMENT_SHADER, FRAG]]) {
    const s = gl.createShader(type);
    gl.shaderSource(s, src);
    gl.compileShader(s);
    gl.attachShader(program, s);
  }
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
    console.error("shader riak gagal:", gl.getProgramInfoLog(program));
    return () => {};
  }
  gl.useProgram(program);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.bindAttribLocation(program, 0, "p");
  gl.vertexAttribPointer(gl.getAttribLocation(program, "p"), 2, gl.FLOAT, false, 0, 0);
  const uSize = gl.getUniformLocation(program, "size");
  const uDrops = gl.getUniformLocation(program, "drops");

  let drops = [];
  let frame = 0;

  function draw(now) {
    drops = drops.filter((d) => (now - d.t) / 1000 < LIFE);
    // Satu piksel kanvas per piksel CSS sudah cukup halus untuk riak.
    const w = canvas.clientWidth;
    const h = canvas.clientHeight;
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }
    gl.viewport(0, 0, w, h);
    const data = new Float32Array(MAX * 4);
    drops.forEach((d, i) => data.set([d.x, d.y, Math.max(0, now - d.t) / 1000, d.power], i * 4));
    gl.uniform2f(uSize, w, h);
    gl.uniform4fv(uDrops, data);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    if (drops.length) gl.drawArrays(gl.TRIANGLES, 0, 3);
    frame = drops.length ? requestAnimationFrame(draw) : 0;
  }

  return (x, y, power = 1) => {
    drops = [...drops.slice(1 - MAX), { x, y, power, t: performance.now() }];
    frame ||= requestAnimationFrame(draw);
  };
}

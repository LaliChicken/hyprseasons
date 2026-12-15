// hyprseasons: one instanced-quad pipeline for every sprite, one for pile strips.
// Everything is premultiplied alpha in sRGB-encoded values (like cairo/GTK).

struct U {
    screen: vec2<f32>,
    litter_size: vec2<f32>,
    litter_uv: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

fn to_clip(p: vec2<f32>) -> vec4<f32> {
    return vec4<f32>(p.x / u.screen.x * 2.0 - 1.0, 1.0 - p.y / u.screen.y * 2.0, 0.0, 1.0);
}

// ── sprites ──

struct InstIn {
    @location(0) origin: vec2<f32>,
    @location(1) offset: vec2<f32>,
    @location(2) size: vec2<f32>,
    @location(3) uv: vec4<f32>,
    @location(4) rot: f32,
    @location(5) alpha: f32,
    @location(6) tint: vec4<f32>,
};

struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) col: vec4<f32>,
};

@vertex
fn vs_inst(@builtin(vertex_index) vi: u32, i: InstIn) -> VOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
    );
    let c = corners[vi];
    let local = i.offset + c * i.size;
    let s = sin(i.rot);
    let k = cos(i.rot);
    let p = i.origin + vec2<f32>(local.x * k - local.y * s, local.x * s + local.y * k);
    var o: VOut;
    o.pos = to_clip(p);
    o.uv = mix(i.uv.xy, i.uv.zw, c);
    o.col = i.tint * i.alpha;
    return o;
}

@fragment
fn fs_inst(v: VOut) -> @location(0) vec4<f32> {
    return textureSample(atlas, samp, v.uv) * v.col;
}

// ── piles ──

struct PileIn {
    @location(0) pos: vec2<f32>,
    @location(1) depth: f32,
    @location(2) grad: f32,
    @location(3) col_top: vec4<f32>,
    @location(4) col_bot: vec4<f32>,
    @location(5) style: vec4<f32>,
};

struct PileOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) screen: vec2<f32>,
    @location(1) depth: f32,
    @location(2) grad: f32,
    @location(3) col_top: vec4<f32>,
    @location(4) col_bot: vec4<f32>,
    @location(5) style: vec4<f32>,
};

@vertex
fn vs_pile(i: PileIn) -> PileOut {
    var o: PileOut;
    o.pos = to_clip(i.pos);
    o.screen = i.pos;
    o.depth = i.depth;
    o.grad = i.grad;
    o.col_top = i.col_top;
    o.col_bot = i.col_bot;
    o.style = i.style;
    return o;
}

fn premul(c: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(c.rgb * c.a, c.a);
}

@fragment
fn fs_pile(v: PileOut) -> @location(0) vec4<f32> {
    let style = v.style.x;
    let h = v.style.y;
    let rim = 1.0 - smoothstep(0.0, 1.3, v.depth);        // bright line along the surface
    let bottom = smoothstep(h - 0.2, h + 0.8, v.depth);     // faint line where it meets the edge
    if (style < 0.5) {
        // snow: soft white -> pale blue, bright rim, faint shadow line
        var c = mix(v.col_top, v.col_bot, v.grad);
        c = vec4<f32>(mix(c.rgb, vec3<f32>(1.0), rim * 0.9), 1.0);
        c = vec4<f32>(mix(c.rgb, vec3<f32>(0.47, 0.59, 0.75), bottom * 0.35), 1.0);
        return premul(c);
    } else if (style < 1.5) {
        // water: translucent, with a bright waterline
        var c = mix(vec4<f32>(v.col_top.rgb, 0.62), vec4<f32>(v.col_bot.rgb, 0.75), v.grad);
        let line = rim * step(0.35, h);
        c = mix(c, vec4<f32>(0.94, 0.95, 1.0, 0.85), line);
        return premul(c);
    }
    // leaves & petals: tiled litter, darker deeper down, with a rim
    let t = fract(v.screen / u.litter_size);
    let uv = mix(u.litter_uv.xy, u.litter_uv.zw, t);
    var c = textureSample(atlas, samp, uv);
    if (style > 4.5) {
        // hay: golden, shadowy between the strands lower down, sunny on top
        c = vec4<f32>(mix(c.rgb, vec3<f32>(0.62, 0.4, 0.12) * c.a, v.grad * 0.34), c.a);
        c = vec4<f32>(mix(c.rgb, vec3<f32>(1.0, 0.86, 0.42) * c.a, 0.22), c.a);
        let sun = rim * step(0.8, h) * 0.5;
        c = vec4<f32>(mix(c.rgb, vec3<f32>(1.0, 0.94, 0.66) * c.a, sun), c.a);
        return c;
    }
    if (style > 3.5) {
        // sand: warmer and darker underneath, a sunlit rim on top
        c = vec4<f32>(mix(c.rgb, vec3<f32>(0.55, 0.38, 0.22) * c.a, v.grad * 0.35), c.a);
        let lit = rim * step(0.6, h) * 0.55;
        c = vec4<f32>(mix(c.rgb, vec3<f32>(1.0, 0.97, 0.88) * c.a, lit), c.a);
        return c;
    }
    if (style > 2.5) {
        // petals: soft rosy shade underneath, pale glowing rim
        c = vec4<f32>(mix(c.rgb, vec3<f32>(0.62, 0.32, 0.45) * c.a, v.grad * 0.3), c.a);
        let glow = rim * step(0.8, h) * 0.6;
        c = vec4<f32>(mix(c.rgb, vec3<f32>(1.0, 0.96, 0.98) * c.a, glow), c.a);
        return c;
    }
    let shade = v.grad * 0.45;
    c = vec4<f32>(mix(c.rgb, vec3<f32>(0.12, 0.06, 0.02) * c.a, shade), c.a);
    let warm = rim * step(1.0, h) * 0.55;
    c = vec4<f32>(mix(c.rgb, vec3<f32>(1.0, 0.82, 0.45), warm), c.a);
    return c;
}

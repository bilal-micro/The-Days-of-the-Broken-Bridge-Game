fn fs_material(in: MaterialInput, u: MaterialUniform) -> vec4<f32> {
    let d = distance(in.uv, vec2<f32>(0.5, 0.5)) * 1.41421356;
    let edge = smoothstep(u.p1.x, u.p1.y, d);
    let vign = clamp(edge * u.p1.z, 0.0, 1.0);
    let center = clamp(u.p1.w * (1.0 - 0.35 * edge), 0.0, 1.0);
    let flash = clamp(u.p2.a, 0.0, 1.0);
    let rgb = mix(u.p0.rgb, u.p2.rgb, flash);
    let alpha = clamp(vign + center + flash, 0.0, 1.0);
    return vec4<f32>(rgb * (1.0 + u.p3.x * 0.15), alpha);
}

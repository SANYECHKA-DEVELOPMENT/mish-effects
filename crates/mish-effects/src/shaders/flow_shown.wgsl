
// The way itself, in pixels: to the right in red, down in green.
@fragment
fn fs_flow_shown(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let v = way1(place(pos));
    return finished(vec4<f32>(v, 0.0, 1.0));
}

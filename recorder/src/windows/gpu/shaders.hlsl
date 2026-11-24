Texture2D frame : register(t0);
SamplerState smooth : register(s0);

static const float3 LUMA = float3(0.2126, 0.7152, 0.0722);

struct Corner {
    float4 position : SV_Position;
    float2 uv : TEXCOORD0;
};

Corner fullscreen(uint id : SV_VertexID) {
    float2 uv = float2((id << 1) & 2, id & 2);
    Corner corner;
    corner.position = float4(uv * float2(2.0, -2.0) + float2(-1.0, 1.0), 0.0, 1.0);
    corner.uv = uv;
    return corner;
}

float luma(Corner corner) : SV_Target {
    float3 rgb = frame.Load(int3(corner.position.xy, 0)).rgb;
    return dot(rgb, LUMA) * (219.0 / 255.0) + 16.0 / 255.0;
}

float2 chroma(Corner corner) : SV_Target {
    int2 origin = int2(corner.position.xy) * 2;
    float3 rgb = (frame.Load(int3(origin, 0)).rgb + frame.Load(int3(origin + int2(1, 0), 0)).rgb
        + frame.Load(int3(origin + int2(0, 1), 0)).rgb + frame.Load(int3(origin + int2(1, 1), 0)).rgb) * 0.25;
    float y = dot(rgb, LUMA);
    float2 difference = float2((rgb.b - y) / 1.8556, (rgb.r - y) / 1.5748);
    return difference * (224.0 / 255.0) + 128.0 / 255.0;
}

float4 thumbnail(Corner corner) : SV_Target {
    float2 step = float2(ddx(corner.uv.x), ddy(corner.uv.y)) * 0.25;
    float3 rgb = frame.Sample(smooth, corner.uv + float2(-step.x, -step.y)).rgb
        + frame.Sample(smooth, corner.uv + float2(step.x, -step.y)).rgb
        + frame.Sample(smooth, corner.uv + float2(-step.x, step.y)).rgb
        + frame.Sample(smooth, corner.uv + float2(step.x, step.y)).rgb;
    return float4(rgb * 0.25, 1.0);
}

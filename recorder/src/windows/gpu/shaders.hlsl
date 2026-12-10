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

float3 encoded(float3 light) {
    light = saturate(light);
    return light <= 0.0031308 ? light * 12.92 : 1.055 * pow(light, 1.0 / 2.4) - 0.055;
}

float3 game(Corner corner, bool flip) {
    int2 position = int2(corner.position.xy);
    if (flip) {
        uint width, height;
        frame.GetDimensions(width, height);
        position.y = int(height) - 1 - position.y;
    }
    return frame.Load(int3(position, 0)).rgb;
}

float4 game_upright(Corner corner) : SV_Target {
    return float4(game(corner, false), 1.0);
}

float4 game_flipped(Corner corner) : SV_Target {
    return float4(game(corner, true), 1.0);
}

float4 game_linear(Corner corner) : SV_Target {
    return float4(encoded(game(corner, false)), 1.0);
}

float4 game_linear_flipped(Corner corner) : SV_Target {
    return float4(encoded(game(corner, true)), 1.0);
}

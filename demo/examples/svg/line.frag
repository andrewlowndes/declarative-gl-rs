precision highp float;

uniform vec2 iResolution;
uniform vec4 fill_color;

flat in int varying_frontface;
flat in vec4 varying_line;

out vec4 fragColor;

const float EPSILON = 0.00001;

struct Line {
    vec2 a;
    vec2 b;
    vec2 dir;
    float det;
};

struct Aabb {
    vec2 min;
    vec2 max;
};

float det2(in vec2 a, in vec2 b) {
    return determinant(mat2(a, b));
}

Line line_from_points(in vec2 a, in vec2 b) {
    return Line(a, b, b - a, det2(a, b));
}

vec2 intersect_line_at_x(in Line line, in float x) {
    return vec2(x, (line.det - (line.dir.y * x)) / -line.dir.x);
}

vec2 intersect_line_at_y(in Line line, in float y) {
    return vec2((line.det + (line.dir.x * y)) / line.dir.y, y);
}

Aabb aabb_from_points(in vec2 a, in vec2 b) {
    return Aabb(min(a, b), max(a, b));
}

float aabb_area(in Aabb aabb) {
    return (aabb.max.x - aabb.min.x) * (aabb.max.y - aabb.min.y);
}

bool pointInsideLine(in Line line, in vec2 pos) {
    return det2(pos - line.a, line.b - line.a) >= 0.0;
}

float splitBox(in Aabb box, in Line line) {
    vec2 top_left = vec2(box.min.x, box.max.y);
    vec2 top_right = box.max;
    vec2 bottom_left = box.min;
    vec2 bottom_right = vec2(box.max.x, box.min.y);

    // new logic
    // TODO: optimise by removing conditions
    if (pointInsideLine(line, top_left)) {
        if (pointInsideLine(line, bottom_left)) {
            return aabb_area(box);
        }
        
        if (pointInsideLine(line, bottom_right)) {
            // left to bottom
            vec2 collPoint1 = intersect_line_at_y(line, box.min.y);
            vec2 collPoint2 = intersect_line_at_x(line, box.min.x);
            
            Aabb coll_aabb = aabb_from_points(collPoint1, collPoint2);
            return aabb_area(box) - (aabb_area(coll_aabb) / 2.0);
        }

        // left to right
        vec2 collPoint1 = intersect_line_at_x(line, box.min.x);
        vec2 collPoint2 = intersect_line_at_x(line, box.max.x);
        
        Aabb coll_aabb = aabb_from_points(collPoint1, collPoint2);
        return aabb_area(Aabb(vec2(box.min.x, coll_aabb.min.y), box.max)) - (aabb_area(coll_aabb) / 2.0);
    }
    
    if (pointInsideLine(line, top_right)) {
        if (pointInsideLine(line, bottom_left)) {
            // left to top
            vec2 collPoint1 = intersect_line_at_x(line, box.min.x);
            vec2 collPoint2 = intersect_line_at_y(line, box.max.y);

            Aabb coll_aabb = aabb_from_points(collPoint1, collPoint2);
            return aabb_area(box) - (aabb_area(coll_aabb) / 2.0);
        }
        
        if (pointInsideLine(line, bottom_right)) {
            // top to bottom
            vec2 collPoint1 = intersect_line_at_y(line, box.max.y);
            vec2 collPoint2 = intersect_line_at_y(line, box.min.y);
            
            Aabb coll_aabb = aabb_from_points(collPoint1, collPoint2);
            return aabb_area(Aabb(vec2(coll_aabb.min.x, box.min.y), box.max)) - (aabb_area(coll_aabb) / 2.0);
        }

        // top to right
        vec2 collPoint1 = intersect_line_at_y(line, box.max.y);
        vec2 collPoint2 = intersect_line_at_x(line, box.max.x);
        
        Aabb coll_aabb = aabb_from_points(collPoint1, collPoint2);
        return aabb_area(coll_aabb) / 2.0;
    }
    
    if (pointInsideLine(line, bottom_left)) {
        // left to right
        vec2 collPoint1 = intersect_line_at_x(line, box.min.x);
        vec2 collPoint2 = intersect_line_at_x(line, box.max.x);
        
        Aabb coll_aabb = aabb_from_points(collPoint1, collPoint2);
        return aabb_area(Aabb(box.min, vec2(box.max.x, coll_aabb.max.y))) - (aabb_area(coll_aabb) / 2.0);
    }
    
    if (pointInsideLine(line, bottom_right)) {
        // bottom to right
        vec2 collPoint1 = intersect_line_at_x(line, box.max.x);
        vec2 collPoint2 = intersect_line_at_y(line, box.min.y);

        Aabb coll_aabb = aabb_from_points(collPoint1, collPoint2);
        return aabb_area(coll_aabb) / 2.0;
    }
    
    //must be outside
    return 0.0;
}

void main() {
    vec2 fragCoord = floor(gl_FragCoord.xy);
    
    Aabb box = Aabb(fragCoord, fragCoord + 1.0);

    Line line = line_from_points(varying_line.xy, varying_line.zw);

    Aabb line_aabb = Aabb(min(line.a, line.b), max(line.a, line.b));
    
    float new_left = clamp(line_aabb.min.x, box.min.x, box.max.x);
    float new_bottom = clamp(line_aabb.min.y, box.min.y, box.max.y);
    float new_top = clamp(line_aabb.max.y, box.min.y, box.max.y);
    
    Aabb limited_box = Aabb(vec2(new_left, new_bottom), vec2(box.max.x, new_top));
    
    float area = 0.0;

    if ((limited_box.max.x - limited_box.min.x) > EPSILON && (limited_box.max.y - limited_box.min.y) > EPSILON) {
        area = splitBox(limited_box, line);
    }

    fragColor = fill_color * area * varying_frontface;
}

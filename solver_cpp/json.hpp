#pragma once
// Minimal self-contained JSON parser for contest input format.
#include <cctype>
#include <cstdlib>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

struct RawPiece {
    std::string id;
    int quantity = 1;
    bool is_circle = false;
    double radius = 0.0;
    std::vector<std::pair<double, double>> vertices;
};

struct RawProblem {
    double L = 6000.0;
    double W = 1500.0;
    std::vector<RawPiece> pieces;
};

class JsonParser {
    const std::string& s;
    size_t pos = 0;

    void skip_ws() {
        while (pos < s.size() && std::isspace((unsigned char)s[pos])) pos++;
    }
    void expect(char c) {
        skip_ws();
        if (pos >= s.size() || s[pos] != c)
            throw std::runtime_error(std::string("JSON expected '") + c + "'");
        pos++;
    }
    bool peek(char c) {
        skip_ws();
        return pos < s.size() && s[pos] == c;
    }
    std::string parse_string() {
        expect('"');
        std::string out;
        while (pos < s.size() && s[pos] != '"') {
            if (s[pos] == '\\' && pos + 1 < s.size()) {
                pos++;
                char e = s[pos++];
                if (e == 'n') out.push_back('\n');
                else if (e == 't') out.push_back('\t');
                else if (e == 'r') out.push_back('\r');
                else out.push_back(e);
            } else {
                out.push_back(s[pos++]);
            }
        }
        expect('"');
        return out;
    }
    double parse_number() {
        skip_ws();
        const char* start = s.c_str() + pos;
        char* end = nullptr;
        double v = std::strtod(start, &end);
        if (end == start) throw std::runtime_error("JSON expected number");
        pos = (size_t)(end - s.c_str());
        return v;
    }
    void skip_value() {
        skip_ws();
        if (pos >= s.size()) return;
        char c = s[pos];
        if (c == '"') {
            parse_string();
        } else if (c == '{') {
            pos++;
            if (!peek('}')) {
                while (true) {
                    parse_string();
                    expect(':');
                    skip_value();
                    if (peek(',')) { pos++; continue; }
                    break;
                }
            }
            expect('}');
        } else if (c == '[') {
            pos++;
            if (!peek(']')) {
                while (true) {
                    skip_value();
                    if (peek(',')) { pos++; continue; }
                    break;
                }
            }
            expect(']');
        } else if (c == 't') {
            pos += 4;
        } else if (c == 'f') {
            pos += 5;
        } else if (c == 'n') {
            pos += 4;
        } else {
            parse_number();
        }
    }
    RawPiece parse_piece() {
        RawPiece p;
        expect('{');
        if (!peek('}')) {
            while (true) {
                std::string k = parse_string();
                expect(':');
                if (k == "id") {
                    skip_ws();
                    if (s[pos] == '"') p.id = parse_string();
                    else p.id = std::to_string((long long)parse_number());
                } else if (k == "quantity") {
                    p.quantity = (int)parse_number();
                } else if (k == "radius") {
                    p.is_circle = true;
                    p.radius = parse_number();
                } else if (k == "vertices") {
                    expect('[');
                    if (!peek(']')) {
                        while (true) {
                            expect('[');
                            double x = parse_number();
                            expect(',');
                            double y = parse_number();
                            expect(']');
                            p.vertices.emplace_back(x, y);
                            if (peek(',')) { pos++; continue; }
                            break;
                        }
                    }
                    expect(']');
                } else {
                    skip_value();
                }
                if (peek(',')) { pos++; continue; }
                break;
            }
        }
        expect('}');
        return p;
    }

public:
    explicit JsonParser(const std::string& text) : s(text) {}

    RawProblem parse() {
        RawProblem pr;
        expect('{');
        if (!peek('}')) {
            while (true) {
                std::string k = parse_string();
                expect(':');
                if (k == "L") {
                    pr.L = parse_number();
                } else if (k == "W") {
                    pr.W = parse_number();
                } else if (k == "pieces") {
                    expect('[');
                    if (!peek(']')) {
                        while (true) {
                            RawPiece rp = parse_piece();
                            if (rp.quantity > 0) pr.pieces.push_back(std::move(rp));
                            if (peek(',')) { pos++; continue; }
                            break;
                        }
                    }
                    expect(']');
                } else {
                    skip_value();
                }
                if (peek(',')) { pos++; continue; }
                break;
            }
        }
        expect('}');
        return pr;
    }
};

inline std::string json_escape(const std::string& s) {
    std::string out;
    out.reserve(s.size() + 2);
    out.push_back('"');
    for (char c : s) {
        if (c == '"' || c == '\\') out.push_back('\\');
        out.push_back(c);
    }
    out.push_back('"');
    return out;
}

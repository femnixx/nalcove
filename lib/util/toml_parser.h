#pragma once

#include <string>
#include <unordered_map>
#include <vector>
#include <variant>
#include <optional>
#include <stdexcept>
#include <fstream>
#include <sstream>
#include <cctype>

namespace notch::util {

struct TomlValue;
using TomlTable = std::unordered_map<std::string, TomlValue>;
using TomlArray = std::vector<TomlValue>;

struct TomlValue {
    using Type = std::variant<std::monostate, int64_t, double, bool, std::string, TomlArray, TomlTable>;
    Type data;

    TomlValue() = default;
    TomlValue(int64_t v) : data(v) {}
    TomlValue(double v) : data(v) {}
    TomlValue(bool v) : data(v) {}
    TomlValue(const std::string& v) : data(v) {}
    TomlValue(std::string&& v) : data(std::move(v)) {}
    TomlValue(const TomlArray& v) : data(v) {}
    TomlValue(const TomlTable& v) : data(v) {}

    bool is_table() const { return std::holds_alternative<TomlTable>(data); }
    bool is_array() const { return std::holds_alternative<TomlArray>(data); }
    bool is_string() const { return std::holds_alternative<std::string>(data); }
    bool is_integer() const { return std::holds_alternative<int64_t>(data); }
    bool is_bool() const { return std::holds_alternative<bool>(data); }
    bool is_double() const { return std::holds_alternative<double>(data); }

    TomlTable& as_table() { return std::get<TomlTable>(data); }
    const TomlTable& as_table() const { return std::get<TomlTable>(data); }
    TomlArray& as_array() { return std::get<TomlArray>(data); }
    const TomlArray& as_array() const { return std::get<TomlArray>(data); }
    std::string& as_string() { return std::get<std::string>(data); }
    const std::string& as_string() const { return std::get<std::string>(data); }
    int64_t& as_integer() { return std::get<int64_t>(data); }
    int64_t as_integer() const { return std::get<int64_t>(data); }
    bool& as_bool() { return std::get<bool>(data); }
    bool as_bool() const { return std::get<bool>(data); }
    double& as_double() { return std::get<double>(data); }
    double as_double() const { return std::get<double>(data); }

    TomlTable& ensure_table() {
        if (!is_table()) data = Type(TomlTable{});
        return as_table();
    }
};

class TomlParser {
public:
    explicit TomlParser(std::string text) : text_(std::move(text)), pos_(0) {}

    TomlTable parse() {
        TomlTable root;
        TomlTable* current = &root;
        while (pos_ < text_.size()) {
            skip_whitespace_and_comments();
            if (pos_ >= text_.size()) break;
            if (text_[pos_] == '[') {
                current = parse_table_header(root);
            } else {
                parse_key_value(*current);
            }
        }
        return root;
    }

    static TomlTable parse_file(const std::string& path) {
        std::ifstream in(path);
        if (!in) throw std::runtime_error("cannot open toml: " + path);
        std::stringstream ss;
        ss << in.rdbuf();
        return TomlParser(ss.str()).parse();
    }

private:
    std::string text_;
    size_t pos_;

    char peek() { return pos_ < text_.size() ? text_[pos_] : '\0'; }
    char next() { return pos_ < text_.size() ? text_[pos_++] : '\0'; }

    void skip_whitespace_and_comments() {
        while (pos_ < text_.size()) {
            char c = text_[pos_];
            if (c == ' ' || c == '\t' || c == '\r' || c == '\n') { ++pos_; continue; }
            if (c == '#') { while (pos_ < text_.size() && text_[pos_] != '\n') ++pos_; continue; }
            break;
        }
    }

    TomlTable* parse_table_header(TomlTable& root) {
        next(); // consume '['
        bool dotted_array = false;
        if (peek() == '[') { next(); dotted_array = true; }
        skip_whitespace_and_comments();
        std::vector<std::string> keys;
        while (pos_ < text_.size() && text_[pos_] != ']') {
            skip_whitespace_and_comments();
            keys.push_back(parse_bare_key());
            skip_whitespace_and_comments();
            if (peek() == '.') { next(); continue; }
            break;
        }
        if (pos_ < text_.size()) next(); // consume ']'
        if (dotted_array) {
            while (pos_ < text_.size() && text_[pos_] != ']') next();
            if (pos_ < text_.size()) next();
        }
        TomlTable* cur = &root;
        for (auto& k : keys) {
            auto it = cur->find(k);
            if (it == cur->end()) {
                (*cur)[k] = TomlValue{TomlTable{}};
                it = cur->find(k);
            }
            cur = &it->second.ensure_table();
        }
        return cur;
    }

    std::string parse_bare_key() {
        std::string key;
        while (pos_ < text_.size()) {
            char c = text_[pos_];
            if (std::isalnum(c) || c == '-' || c == '_') { key += c; ++pos_; }
            else break;
        }
        return key;
    }

    void parse_key_value(TomlTable& table) {
        std::string key = parse_bare_key();
        skip_whitespace_and_comments();
        if (peek() != '=') return;
        next(); // consume '='
        skip_whitespace_and_comments();
        TomlValue v = parse_value();
        table.emplace(key, v);
    }

    TomlValue parse_value() {
        skip_whitespace_and_comments();
        char c = peek();
        if (c == '"' || c == '\'') return parse_string();
        if (c == '[') return parse_array();
        if (c == '{') return parse_inline_table();
        if (c == 't' || c == 'f') return parse_bool();
        if (c == '-' || std::isdigit(c)) return parse_number();
        return TomlValue{};
    }

    TomlValue parse_string() {
        char quote = next();
        std::string s;
        while (pos_ < text_.size() && text_[pos_] != quote) {
            if (text_[pos_] == '\\' && pos_ + 1 < text_.size()) {
                ++pos_;
                char e = text_[pos_];
                switch (e) {
                    case 'n': s += '\n'; break;
                    case 't': s += '\t'; break;
                    case '"': s += '"'; break;
                    case '\'': s += '\''; break;
                    case '\\': s += '\\'; break;
                    default: s += e; break;
                }
            } else {
                s += text_[pos_];
            }
            ++pos_;
        }
        if (pos_ < text_.size()) next(); // closing quote
        return TomlValue{std::move(s)};
    }

    TomlValue parse_bool() {
        if (text_.compare(pos_, 4, "true") == 0) { pos_ += 4; return TomlValue{true}; }
        if (text_.compare(pos_, 5, "false") == 0) { pos_ += 5; return TomlValue{false}; }
        return TomlValue{false};
    }

    TomlValue parse_number() {
        size_t start = pos_;
        if (peek() == '-') ++pos_;
        while (pos_ < text_.size() && std::isdigit(text_[pos_])) ++pos_;
        bool is_double = false;
        if (peek() == '.') { is_double = true; ++pos_; while (pos_ < text_.size() && std::isdigit(text_[pos_])) ++pos_; }
        std::string num = text_.substr(start, pos_ - start);
        if (is_double) return TomlValue{std::stod(num)};
        return TomlValue{(int64_t)std::stoll(num)};
    }

    TomlValue parse_array() {
        next(); // '['
        TomlArray arr;
        while (pos_ < text_.size() && text_[pos_] != ']') {
            skip_whitespace_and_comments();
            if (peek() == ']') break;
            arr.push_back(parse_value());
            skip_whitespace_and_comments();
            if (peek() == ',') next();
        }
        if (pos_ < text_.size()) next(); // ']'
        return TomlValue{std::move(arr)};
    }

    TomlValue parse_inline_table() {
        next(); // '{'
        TomlTable tbl;
        while (pos_ < text_.size() && text_[pos_] != '}') {
            skip_whitespace_and_comments();
            if (peek() == '}') break;
            std::string key = parse_bare_key();
            skip_whitespace_and_comments();
            if (peek() != '=') break;
            next();
            skip_whitespace_and_comments();
            tbl.emplace(key, parse_value());
            skip_whitespace_and_comments();
            if (peek() == ',') next();
        }
        if (pos_ < text_.size()) next(); // '}'
        return TomlValue{std::move(tbl)};
    }
};

inline std::optional<TomlValue> toml_get(const TomlTable& table, const std::string& dotted_key) {
    size_t dot = dotted_key.find('.');
    if (dot == std::string::npos) {
        auto it = table.find(dotted_key);
        if (it == table.end()) return std::nullopt;
        return it->second;
    }
    std::string first = dotted_key.substr(0, dot);
    std::string rest = dotted_key.substr(dot + 1);
    auto it = table.find(first);
    if (it == table.end() || !it->second.is_table()) return std::nullopt;
    return toml_get(it->second.as_table(), rest);
}

} // namespace notch::util

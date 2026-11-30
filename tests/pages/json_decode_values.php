<?php
// json_decode() into objects and arrays, json_validate(), and what each leaves for
// json_last_error().
$texts = [
    '{"a":1,"b":{"c":[1,{"d":null}]},"":2,"0":3,"x y":4}',
    '[1,2,{"a":[]},{},[]]',
    '{"outer":{"inner":{"deepest":{}}},"next":{"x":1},"empty":{}}',
    '{"a":1,"a":2,"b":{"c":1,"c":{"d":2}}}',
    '{"123":1,"-5":2,"07":3,"1.5":4}',
    '"é😀\n\t\"\\\/"',
    '12345678901234567890', '-12345678901234567890', '9223372036854775807', '9223372036854775808',
    '1.0', '-0', '-0.0', '1e2', '1E-2', '0.1', '123.456e10', 'true', 'false', 'null', ' [ 1 , 2 ] ',
];
foreach ($texts as $t) {
    var_dump(json_decode($t));
    var_dump(json_decode($t, true));
    echo json_last_error(), ' ', json_last_error_msg(), "\n";
}
var_dump(json_decode('[12345678901234567890, {"n": -12345678901234567890}]', false, 512, JSON_BIGINT_AS_STRING));
var_dump(json_decode('{"a":{"b":1}}', null, 512, JSON_OBJECT_AS_ARRAY));
var_dump(json_decode('{"a":{"b":1}}', false, 512, JSON_OBJECT_AS_ARRAY));
var_dump(json_decode("\"a\xffb\"", false, 512, JSON_INVALID_UTF8_SUBSTITUTE));
var_dump(json_decode("\"a\xffb\"", false, 512, JSON_INVALID_UTF8_IGNORE));
$o = json_decode('{"123":1,"a":{"-5":2},"":3}');
var_dump($o->{'123'}, $o->a->{'-5'}, $o->{''}, (array)$o);
// Depth: each array and object one level, scalars none.
foreach ([1, 2, 3] as $depth) {
    var_dump(json_decode('[[1]]', true, $depth), json_last_error_msg());
    var_dump(json_decode('1', true, $depth), json_last_error_msg());
}
// The errors.
foreach (['', 'nul', '{', '[1,]', '{"a" 1}', "\"\x01\"", "\"\xff\"", '{"\u0000ab":1}', '"\ud83d"', '[1] [2]', '01', '1.', '.5', '+1', "'a'", '{"a":1,}'] as $t) {
    var_dump(json_decode($t));
    echo json_last_error(), ' ', json_last_error_msg(), "\n";
}
var_dump(json_decode('{"\u0000ab":1}', true));
try {
    json_decode('{', false, 512, JSON_THROW_ON_ERROR);
} catch (JsonException $e) {
    echo get_class($e), ': ', $e->getMessage(), ' ', $e->getCode(), "\n";
}
echo json_last_error(), "\n";
foreach ([0, -1, PHP_INT_MAX] as $depth) {
    try {
        json_decode('1', false, $depth);
    } catch (ValueError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
// json_validate().
foreach (['{"a":1}', '{', '[]', '', '[[1]]', "\"\xff\""] as $t) {
    var_dump(json_validate($t));
    echo json_last_error(), ' ', json_last_error_msg(), "\n";
}
var_dump(json_validate('[[1]]', 1), json_last_error_msg(), json_validate("\"\xff\"", 512, JSON_INVALID_UTF8_IGNORE));
foreach ([[512, JSON_BIGINT_AS_STRING], [0, 0], [512, JSON_THROW_ON_ERROR]] as [$d, $f]) {
    try {
        var_dump(json_validate('{', $d, $f));
    } catch (ValueError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
// A name given twice: its first place, its last value, the values it held let go there.
foreach (['{"a":{"x":{}},"a":{"y":2},"b":{}}', '[{"a":{},"a":{}},{"q":[{},{}]}]', '{"a":1,"b":{"c":1,"c":{"d":2}}}'] as $t) {
    var_dump(json_decode($t), json_decode($t, true));
}

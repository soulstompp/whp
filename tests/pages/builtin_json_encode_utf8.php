<?php
// json_encode on invalid UTF-8 under JSON_INVALID_UTF8_SUBSTITUTE and _IGNORE, keys that are
// not UTF-8, and errors of two kinds.
function v($x) { return var_export($x, true); }
$seqs = ["\xff", "\xc2", "\xc0\xaf", "\xe0\x80\x80", "\xed\xa0\x80", "\xed\xbf\xbf", "\xc2\xc2\x80", "\xf4\x90\x80\x80",
    "\xf0\x80\x80\x80", "\xe2\x82", "\xf0\x9f\x98", "\xf8\x88\x80\x80\x80", "\xe2\x82\xc2\xbf", "\xc2\xc2\xbf", "\x80\x80"];
foreach ($seqs as $i => $q) {
    echo $i, ": ", json_encode("a{$q}b", JSON_INVALID_UTF8_SUBSTITUTE), " ",
        json_encode("a{$q}b", JSON_INVALID_UTF8_SUBSTITUTE | JSON_UNESCAPED_UNICODE), " ",
        json_encode("a{$q}b", JSON_INVALID_UTF8_IGNORE), " ", v(json_encode("a{$q}b")), " ", json_last_error(), "\n";
}
echo "k1: ", v(json_encode(["a\xffb" => 1])), " ", json_last_error(), " ", json_encode(["a\xffb" => 1], JSON_PARTIAL_OUTPUT_ON_ERROR), " ", json_last_error(), "\n";
echo "k2: ", json_encode(["a\xffb" => 1, "ok" => 2], JSON_INVALID_UTF8_SUBSTITUTE), " ", json_encode(["a\xc2\xc2\x80" => [1]], JSON_INVALID_UTF8_IGNORE | JSON_FORCE_OBJECT), "\n";
echo "e1: ", v(json_encode([NAN, "\xff"])), " ", json_last_error(), " ", json_encode([NAN, "\xff"], JSON_PARTIAL_OUTPUT_ON_ERROR), " ", json_last_error(), "\n";
echo "e2: ", json_encode(["\xff", INF], JSON_PARTIAL_OUTPUT_ON_ERROR), " ", json_last_error(), " ", json_last_error_msg(), "\n";
echo "e3: ", json_encode([[[1]], "\xff"], JSON_PARTIAL_OUTPUT_ON_ERROR, 1), " ", json_last_error(), " ", json_last_error_msg(), "\n";
echo "e4: ", v(json_encode([[[1]], NAN], 0, 1)), " ", json_last_error(), " ", json_last_error_msg(), "\n";
try { json_encode(["\xff", NAN], JSON_THROW_ON_ERROR); } catch (JsonException $e) { echo "e5: ", $e->getCode(), " ", $e->getMessage(), "\n"; }

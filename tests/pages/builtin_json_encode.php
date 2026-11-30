<?php
function v($x) { return var_export($x, true); }
echo "1: ", json_encode(null), " ", json_encode(true), " ", json_encode(false), " ", json_encode(0), " ", json_encode(-5), " ", json_encode(PHP_INT_MAX), " ", json_encode(PHP_INT_MIN), "\n";
echo "2: ", json_encode(1.5), " ", json_encode(1.0), " ", json_encode(0.0), " ", json_encode(-0.0), " ", json_encode(0.1), " ", json_encode(0.1 + 0.2), " ", json_encode(1/3), "\n";
echo "3: ", json_encode(1e15), " ", json_encode(1e16), " ", json_encode(1e100), " ", json_encode(1.5e-7), " ", json_encode(-1e-10), " ", json_encode(123456789012345678.0), " ", json_encode(2.0**53), "\n";
echo "4: ", json_encode(""), " ", json_encode("abc"), " ", json_encode("a\"b"), " ", json_encode("a\\b"), " ", json_encode("a/b"), " ", json_encode("</script>"), "\n";
echo "5: ", json_encode("\n\r\t\x08\x0c"), " ", json_encode("\x00\x01\x1f\x7f"), " ", json_encode("'&<>"), "\n";
echo "6: ", json_encode("\xc3\xa9"), " ", json_encode("\xe2\x82\xac"), " ", json_encode("\xf0\x9f\x98\x80"), " ", json_encode("\xe2\x80\xa8\xe2\x80\xa9"), "\n";
echo "7: ", json_encode([]), " ", json_encode([1, 2, 3]), " ", json_encode(['a' => 1]), " ", json_encode([1 => 'a']), " ", json_encode([0 => 'a', 2 => 'b']), " ", json_encode([1 => 'a', 0 => 'b']), "\n";
echo "8: ", json_encode([[1, [2]], ['k' => []]]), " ", json_encode(['' => 1]), " ", json_encode(['1' => 1, '2' => 2]), " ", json_encode([-1 => 'x']), " ", json_encode(['a b' => "\xc3\xa9"]), "\n";
echo "9: ", json_encode([null, true, 1.0, "s"]), " "; $a = [1, 2, 3]; unset($a[2]); echo json_encode($a), " "; unset($a[0]); echo json_encode($a), "\n";
echo "10: ", json_encode("a/b", JSON_UNESCAPED_SLASHES), " ", json_encode("\xc3\xa9", JSON_UNESCAPED_UNICODE), " ", json_encode("\xe2\x80\xa8", JSON_UNESCAPED_UNICODE), " ", json_encode("\xe2\x80\xa8", JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_LINE_TERMINATORS), "\n";
echo "11: ", json_encode("<a href='x'>&\"", JSON_HEX_TAG | JSON_HEX_APOS | JSON_HEX_QUOT | JSON_HEX_AMP), " ", json_encode([], JSON_FORCE_OBJECT), " ", json_encode([1, [2]], JSON_FORCE_OBJECT), "\n";
echo "12: ", json_encode(["1", "1.5", "-2", "1e3", "0x1A", " 1", "abc", "01"], JSON_NUMERIC_CHECK), "\n";
echo "13: ", json_encode(1.0, JSON_PRESERVE_ZERO_FRACTION), " ", json_encode([0.0, -0.0, 10.0], JSON_PRESERVE_ZERO_FRACTION), " ", json_encode(1e25, JSON_PRESERVE_ZERO_FRACTION), "\n";
echo "14: ", json_encode([1, ['a' => 2, 'b' => []], []], JSON_PRETTY_PRINT), "\n";
echo "15: ", json_encode([], JSON_PRETTY_PRINT), " ", json_encode(['a' => []], JSON_PRETTY_PRINT | JSON_FORCE_OBJECT), "\n";
echo "16: ", v(json_encode("\xff")), " ", json_last_error(), " ", json_last_error_msg(), "\n";
echo "17: ", v(json_encode(["ok", "\xff"])), " ", json_last_error(), " ", json_encode("ok"), " ", json_last_error(), " ", json_last_error_msg(), "\n";
echo "18: ", json_encode("a\xffb", JSON_INVALID_UTF8_SUBSTITUTE), " ", json_encode("a\xffb", JSON_INVALID_UTF8_IGNORE), " ", json_encode("a\xffb", JSON_INVALID_UTF8_SUBSTITUTE | JSON_UNESCAPED_UNICODE), "\n";
echo "19: ", json_encode(["a\xff", 1], JSON_PARTIAL_OUTPUT_ON_ERROR), " ", json_last_error(), " ", json_encode([NAN, INF, 1], JSON_PARTIAL_OUTPUT_ON_ERROR), " ", json_last_error(), "\n";
echo "20: ", v(json_encode(NAN)), " ", json_last_error(), " ", json_last_error_msg(), " ", v(json_encode(-INF)), " ", json_last_error_msg(), "\n";
echo "21: ", v(json_encode([[1]], 0, 1)), " ", json_last_error(), " ", json_last_error_msg(), " ", v(json_encode([[1]], 0, 2)), " ", v(json_encode(1, 0, 1)), " ", v(json_encode([], 0, 1)), "\n";
echo "22: ", v(json_encode([[[1]]], JSON_PARTIAL_OUTPUT_ON_ERROR, 1)), " ", json_last_error(), "\n";
echo "25: ", json_encode("12", JSON_NUMERIC_CHECK), " ", json_encode("12.0", JSON_NUMERIC_CHECK), " ", json_encode("1e400", JSON_NUMERIC_CHECK), " ", json_encode("9223372036854775808", JSON_NUMERIC_CHECK), "\n";
echo "26: ", json_encode(9007199254740993), " ", json_encode(0.30000000000000004), " ", json_encode(100.0), " ", json_encode(-1.5e300), "\n";
echo "27: ", JSON_HEX_TAG, " ", JSON_HEX_AMP, " ", JSON_HEX_APOS, " ", JSON_HEX_QUOT, " ", JSON_FORCE_OBJECT, " ", JSON_NUMERIC_CHECK, " ", JSON_UNESCAPED_SLASHES, " ", JSON_PRETTY_PRINT, " ", JSON_UNESCAPED_UNICODE, " ", JSON_PARTIAL_OUTPUT_ON_ERROR, " ", JSON_PRESERVE_ZERO_FRACTION, " ", JSON_UNESCAPED_LINE_TERMINATORS, " ", JSON_INVALID_UTF8_IGNORE, " ", JSON_INVALID_UTF8_SUBSTITUTE, " ", JSON_THROW_ON_ERROR, "\n";
echo "28: ", JSON_ERROR_NONE, JSON_ERROR_DEPTH, JSON_ERROR_STATE_MISMATCH, JSON_ERROR_CTRL_CHAR, JSON_ERROR_SYNTAX, JSON_ERROR_UTF8, " ", JSON_ERROR_RECURSION, JSON_ERROR_INF_OR_NAN, JSON_ERROR_UNSUPPORTED_TYPE, " ", JSON_ERROR_INVALID_PROPERTY_NAME, " ", JSON_ERROR_UTF16, "\n";
echo "29: ", json_encode("\xc3"), "|", json_encode("\xed\xa0\x80"), "|", json_encode("\xc0\xaf"), "|", json_encode("\xf4\x90\x80\x80"), "|", json_encode("a\xc3\xa9\xe2\x82"), "\n";
echo "30: ", json_encode([1 => 1, 2 => 2], JSON_PRETTY_PRINT), "\n";
echo "31: ", json_encode(["x" => ["y" => [1, 2]]], JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES), "\n";
echo "32: ", json_encode([0.1, 1e-7, 1e21, 1e20, 123e-20, 5e-324, 1.7976931348623157e308]), "\n";
// 33: in ../refuse/builtin_json_encode_depth_range.php

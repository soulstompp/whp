<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(str_contains("abc", "b")), " ", v(str_contains("abc", "d")), " ", v(str_contains("abc", "")), " ", v(str_contains("", "")), " ", v(str_contains("", "a")), "\n";
echo "2: ", v(str_contains("abc", "B")), " ", v(str_contains("abc", "abc")), " ", v(str_contains("abc", "abcd")), " ", v(str_contains("abc", "bc")), "\n";
echo "3: ", v(str_contains("a\0b", "\0")), " ", v(str_contains("a\0b", "\0b")), " ", v(str_contains("h\xc3\xa9", "\xa9")), "\n";
echo "4: ", v(str_contains(12345, 34)), " ", v(str_contains(1.5, ".")), " ", v(str_contains(true, "1")), " ", v(str_contains(false, "")), " ", v(str_contains("abc", 0)), "\n";

<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(str_starts_with("abc", "a")), " ", v(str_starts_with("abc", "ab")), " ", v(str_starts_with("abc", "b")), " ", v(str_starts_with("abc", "")), " ", v(str_starts_with("", "")), " ", v(str_starts_with("", "a")), "\n";
echo "2: ", v(str_starts_with("abc", "A")), " ", v(str_starts_with("abc", "abc")), " ", v(str_starts_with("abc", "abcd")), "\n";
echo "3: ", v(str_starts_with("\0ab", "\0")), " ", v(str_starts_with("a\0b", "a\0")), " ", v(str_starts_with("\xc3\xa9", "\xc3")), "\n";
echo "4: ", v(str_starts_with(12345, 12)), " ", v(str_starts_with(-5, "-")), " ", v(str_starts_with(1.5, "1.")), " ", v(str_starts_with(true, 1)), " ", v(str_starts_with(false, "")), "\n";

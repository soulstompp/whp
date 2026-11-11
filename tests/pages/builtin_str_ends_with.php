<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(str_ends_with("abc", "c")), " ", v(str_ends_with("abc", "bc")), " ", v(str_ends_with("abc", "b")), " ", v(str_ends_with("abc", "")), " ", v(str_ends_with("", "")), " ", v(str_ends_with("", "a")), "\n";
echo "2: ", v(str_ends_with("abc", "C")), " ", v(str_ends_with("abc", "abc")), " ", v(str_ends_with("abc", "xabc")), " ", v(str_ends_with("a\0", "\0")), " ", v(str_ends_with("\xc3\xa9", "\xa9")), "\n";
echo "3: ", v(str_ends_with(12345, 45)), " ", v(str_ends_with(1.5, ".5")), " ", v(str_ends_with(true, "1")), " ", v(str_ends_with(false, "")), " ", v(str_ends_with("a0", 0)), "\n";

<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(rtrim("  ab  ")), " ", v(rtrim("ab\x0B\0\r\n\t ")), " ", v(rtrim("ab\x0C")), " ", v(rtrim("")), " ", v(rtrim("   ")), "\n";
echo "2: ", v(rtrim("xxabxx", "x")), " ", v(rtrim("abc", "")), " ", v(rtrim("xyzabc", "a..c")), " ", v(rtrim("abc0123", "0..9")), " ", v(rtrim(".a.", ".")), "\n";
echo "3: ", v(rtrim(1231, "1")), " ", v(rtrim(1.50, "5")), " ", v(rtrim("1.000", "0")), " ", v(rtrim("1.000", ".0")), " ", v(rtrim("a\0", "\0")), "\n";

<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(ltrim("  ab  ")), " ", v(ltrim("\t\n\r\0\x0Bab\x0B\0")), " ", v(ltrim("\x0Cab")), " ", v(ltrim("")), " ", v(ltrim("   ")), "\n";
echo "2: ", v(ltrim("xxabxx", "x")), " ", v(ltrim("abc", "")), " ", v(ltrim("abcxyz", "a..c")), " ", v(ltrim("0123abc", "0..9")), " ", v(ltrim(".a.", ".")), "\n";
echo "3: ", v(ltrim(123, "1")), " ", v(ltrim(-1.5, "-")), " ", v(ltrim(true)), " ", v(ltrim(false)), " ", v(ltrim("\0a", "\0")), "\n";

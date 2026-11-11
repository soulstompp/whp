<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(substr("abcdef", 1)), " ", v(substr("abcdef", 1, 3)), " ", v(substr("abcdef", 0)), "\n";
echo "2: ", v(substr("abcdef", -1)), " ", v(substr("abcdef", -2)), " ", v(substr("abcdef", -3, 1)), "\n";
echo "3: ", v(substr("abcdef", 0, -1)), " ", v(substr("abcdef", 2, -1)), " ", v(substr("abcdef", 4, -4)), " ", v(substr("abcdef", -3, -1)), "\n";
echo "4: ", v(substr("abcdef", 6)), " ", v(substr("abcdef", 7)), " ", v(substr("abcdef", 100)), " ", v(substr("abcdef", 6, 1)), "\n";
echo "5: ", v(substr("abcdef", -6)), " ", v(substr("abcdef", -7)), " ", v(substr("abcdef", -100, 2)), "\n";
echo "6: ", v(substr("abcdef", 0, 0)), " ", v(substr("abcdef", 1, 0)), " ", v(substr("abcdef", 0, 100)), " ", v(substr("abcdef", 0, -6)), " ", v(substr("abcdef", 0, -7)), "\n";
echo "7: ", v(substr("abcdef", 1, null)), " ", v(substr("abcdef", -2, null)), "\n";
echo "8: ", v(substr("", 0)), " ", v(substr("", 1)), " ", v(substr("", -1)), " ", v(substr("", 0, 1)), "\n";
echo "9: ", v(substr("abc", PHP_INT_MAX)), " ", v(substr("abc", PHP_INT_MIN)), " ", v(substr("abc", 0, PHP_INT_MAX)), " ", v(substr("abc", 0, PHP_INT_MIN)), "\n";
echo "10: ", v(substr("h\xc3\xa9llo", 1, 1)), " ", v(substr("h\xc3\xa9llo", 1, 2)), " ", v(strlen(substr("h\xc3\xa9llo", 2))), "\n";
echo "11: ", v(substr(12345, 1, 2)), " ", v(substr(1.5, 1)), " ", v(substr(true, 0)), " ", v(substr(false, 0)), " ", v(substr(-12, 0, 1)), "\n";
echo "12: ", v(substr("abcdef", "2")), " ", v(substr("abcdef", "2", "2")), " ", v(substr("abcdef", true)), " ", v(substr("abcdef", false)), " ", v(substr("abcdef", 2.0)), "\n";
echo "13: ", v(substr("abcdef", " 2")), " ", v(substr("abcdef", "2 ")), " ", v(substr("abcdef", "-2")), " ", v(substr("abcdef", "2e0")), "\n";
echo "14: ", v(substr("a\0b\0c", 1, 3)), " ", v(strlen(substr("a\0b", 1))), "\n";
echo "16: ", v(substr("abcdef", -1, -1)), " ", v(substr("abcdef", 5, -1)), " ", v(substr("abcdef", -1, 0)), "\n";
echo "17: ", v(substr(1e20, 0, 5)), " ", v(substr(0.1 + 0.2, 0)), " ", v(substr(-0.0, 0)), " ", v(substr(1e15, 0)), "\n";
echo "18: ", v(substr(PHP_INT_MAX, -3)), " ", v(substr(PHP_INT_MIN, 0, 2)), "\n";

<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(str_pad("ab", 5)), " ", v(str_pad("ab", 5, "-")), " ", v(str_pad("ab", 5, "-", STR_PAD_LEFT)), " ", v(str_pad("ab", 5, "-", STR_PAD_BOTH)), "\n";
echo "2: ", v(str_pad("ab", 6, "-", STR_PAD_BOTH)), " ", v(str_pad("a", 4, "-", STR_PAD_BOTH)), " ", v(str_pad("a", 2, "-", STR_PAD_BOTH)), " ", v(str_pad("", 3, "-", STR_PAD_BOTH)), "\n";
echo "3: ", v(str_pad("ab", 7, "xyz")), " ", v(str_pad("ab", 7, "xyz", STR_PAD_LEFT)), " ", v(str_pad("ab", 7, "xyz", STR_PAD_BOTH)), " ", v(str_pad("ab", 8, "xyz", STR_PAD_BOTH)), "\n";
echo "4: ", v(str_pad("abc", 3)), " ", v(str_pad("abc", 2)), " ", v(str_pad("abc", 0)), " ", v(str_pad("abc", -5)), " ", v(str_pad("abc", PHP_INT_MIN)), "\n";
echo "5: ", v(str_pad("", 0)), " ", v(str_pad("", 3)), " ", v(str_pad("", 3, "ab")), "\n";
echo "6: ", v(STR_PAD_LEFT), " ", v(STR_PAD_RIGHT), " ", v(STR_PAD_BOTH), " ", v(str_pad("a", 3, "*", 0)), " ", v(str_pad("a", 3, "*", 1)), " ", v(str_pad("a", 3, "*", 2)), "\n";
echo "7: ", v(str_pad(5, 3, 0, STR_PAD_LEFT)), " ", v(str_pad(1.5, 6, "0")), " ", v(str_pad(true, 3, "_")), " ", v(str_pad("7", "3", "0", "0")), "\n";
echo "8: ", v(str_pad("h\xc3\xa9", 4, "*")), " ", v(str_pad("a", 4, "\xc3\xa9")), " ", v(strlen(str_pad("a", 4, "\xc3\xa9"))), "\n";
echo "9: ", v(str_pad("a", 3, "\0")), " ", v(str_pad("ab", 5, "12", STR_PAD_BOTH)), " ", v(str_pad("ab", 9, "12", STR_PAD_BOTH)), "\n";
echo "11: ", v(sprintf("[%s]", str_pad("x", 10, "ab", STR_PAD_BOTH))), " ", v(str_pad("abc", 4, "xy", STR_PAD_BOTH)), "\n";
echo "12: ", v(str_pad("1", 5, "0", STR_PAD_LEFT)), " ", v(str_pad("-1", 5, "0", STR_PAD_LEFT)), " ", v(str_pad(-1, 4, 0)), "\n";

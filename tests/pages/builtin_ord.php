<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(ord("A")), " ", v(ord("a")), " ", v(ord("\0")), " ", v(ord("\xff")), " ", v(ord("\x80")), " ", v(ord(" ")), "\n";
echo "2: ", v(ord(1)), " ", v(ord(true)), " ", v(ord(7.0)), " ", v(ord(chr(200))), " ", v(ord("abc"[1])), "\n";

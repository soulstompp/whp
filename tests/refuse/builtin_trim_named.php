<?php
function v($x) { return var_export($x, true); }
echo "8: ", v(trim(string: " a ")), " ", v(trim(characters: "x", string: "xax")), " ", v(trim("a", "a")), " ", v(trim("aaa", "a")), "\n"; // refused here

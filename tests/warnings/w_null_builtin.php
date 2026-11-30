<?php
var_dump(abs(null), sqrt(null), str_repeat("ab", null));
var_dump(in_array(1, [1], null), substr("abc", null, 2), trim(null), json_encode(1, null));
var_dump(@strlen(null));
echo error_get_last()['message'], "\n";
echo str_pad("x", null), "|\n";
function up() { return strtoupper(null); }
var_dump(up());
var_dump(explode(",", null));
var_dump(str_contains(null, null));
var_dump(array_slice([1, 2, 3], null, null, null));
echo "end\n";

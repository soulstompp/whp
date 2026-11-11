<?php
function v($x) { return var_export($x, true); }
echo "5: ", v(str_contains(haystack: "abc", needle: "c")), " ", v(str_contains(needle: "z", haystack: "abc")), "\n"; // refused here

<?php
function v($x) { return var_export($x, true); }
echo "5: ", v(str_starts_with(haystack: "abc", needle: "a")), " ", v(str_starts_with(needle: "b", haystack: "abc")), "\n"; // refused here

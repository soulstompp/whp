<?php
function v($x) { return var_export($x, true); }
echo "15: ", v(substr(string: "abcdef", offset: 2, length: 2)), " ", v(substr("abcdef", length: 2, offset: 1)), "\n"; // refused here

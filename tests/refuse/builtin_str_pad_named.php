<?php
function v($x) { return var_export($x, true); }
echo "10: ", v(str_pad(string: "a", length: 3, pad_type: STR_PAD_LEFT)), " ", v(str_pad("a", 3, pad_type: STR_PAD_BOTH)), "\n"; // refused here

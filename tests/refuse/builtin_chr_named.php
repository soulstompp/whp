<?php
function v($x) { return var_export($x, true); }
echo "4: ", v(chr(codepoint: 67)), " ", v(chr(" 66")), " ", v(chr("66 ")), "\n"; // refused here

<?php
function v($x) { return var_export($x, true); }
echo "7: ", v(strcmp(string1: "a", string2: "b")), " ", v(strcmp(string2: "a", string1: "b")), " ", v(strcmp("h\xc3\xa9", "he")), "\n"; // refused here

<?php
function v($x) { return var_export($x, true); }
echo "26: ", json_encode(value: [1], flags: JSON_FORCE_OBJECT), " ", json_encode(9007199254740993), " ", json_encode(0.30000000000000004), " ", json_encode(100.0), " ", json_encode(-1.5e300), "\n"; // refused here

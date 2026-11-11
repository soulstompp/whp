<?php
function s($x) { if (gettype($x) === 'array') { $o = []; foreach ($x as $k => $y) { $o[] = var_export($k, true) . "=>" . s($y); } return "[" . implode(",", $o) . "]"; } return var_export($x, true); }
echo "9: ", s(explode(separator: ",", string: "a,b", limit: 1)), " ", s(explode(",", "a,b", "2")), "\n"; // refused here

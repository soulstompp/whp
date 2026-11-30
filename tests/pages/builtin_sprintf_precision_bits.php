<?php
// sprintf: a precision on b, o, x and X writes no digits, and the width is filled all the same.
foreach (['%.2x', '%.0x', '%.X', '%.1b', '%.3o', '%5.2x', '%-6.1X', "%'*8.2x", '%08.1o', '%+.2b', '%x', '%5x'] as $f) {
    foreach ([255, -1, 0, "17", 3.9, true] as $v) {
        echo $f, ' ', var_export($v, true), ' [', sprintf($f, $v), "]\n";
    }
}

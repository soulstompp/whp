<?php
// sprintf: a bare point before s is a precision of 0, and a precision cuts the string.
foreach (['%.s', '%5.s', '%-5.s|', '%.0s', '%.3s', '%.10s', "%'#10.2s", '%-8.4s|', '%08.2s'] as $f) {
    foreach (['abcdef', '', 12345, 1.5, true, null] as $v) {
        echo $f, ' ', var_export($v, true), ' [', sprintf($f, $v), "]\n";
    }
}

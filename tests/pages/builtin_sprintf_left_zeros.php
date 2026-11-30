<?php
// sprintf: left-aligned with a zero flag, the width is filled with zeros after the text, a
// number's sign and all.
foreach (['%-05d', '%0-5d', '%-+05d', '%-05u', '%-08.3f', '%-08.2F', '%-012e', '%-010x', '%-08b', '%-06o', '%-06s', '%-08g', '%-3d', '%05d', '%+05d'] as $f) {
    foreach ([42, -42, 0, 3.25, "7"] as $v) {
        echo $f, ' ', var_export($v, true), ' [', sprintf($f, $v), "]\n";
    }
}

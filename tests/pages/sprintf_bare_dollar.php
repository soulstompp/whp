<?php
// A `$` straight after `%` numbers no argument; after flags or a width it is no conversion.
foreach (['%$s', '%$', 'x%$', '%$d', '%-$s', '%0$s', '%1$$s', '%5.$s', '%*$s', '%2147483647$s',
          '%2$s %1$s', '%%$s'] as $f) {
    try {
        var_dump(sprintf($f, 'a', 3));
    } catch (\Throwable $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
try {
    printf('%$s', 'a');
} catch (ValueError $e) {
    echo $e->getMessage(), "\n";
}

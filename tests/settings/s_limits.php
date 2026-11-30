<?php
// The limits on what a request's input holds, read on the command line, which has none.
foreach (['post_max_size', 'upload_max_filesize', 'max_input_vars', 'max_input_nesting_level', 'max_file_uploads', 'file_uploads', 'enable_post_data_reading'] as $k) {
    echo $k, " = ", var_export(ini_get($k), true), " ", var_export(ini_set($k, '1'), true), "\n";
}
echo count($_POST), count($_FILES), "\n";

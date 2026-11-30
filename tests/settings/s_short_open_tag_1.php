a<? echo 1; ?>b<?= 2 ?>c<?php echo 3; ?>d<?echo 5?>e
<?php
echo var_export(ini_get('short_open_tag'), true), " ", var_export(ini_set('short_open_tag', '0'), true), "\n";

a<? echo 1; ?>b<?xml version="1.0"?>c<?= 2 ?>d<?php echo 3; ?>e<?phpx echo 4; ?>f
<?php
echo var_export(ini_get('short_open_tag'), true), " ", var_export(ini_set('short_open_tag', '1'), true), "\n";

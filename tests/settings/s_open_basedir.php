<?php
echo ini_get('open_basedir'), "\n";
include 'inc/beside.php';
include __DIR__ . '/inc/ipa/x.php';
var_dump(ini_get('open_basedir'));

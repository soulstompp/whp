<?php
echo "a\n";
${'_GET'} = 'shadow';
var_dump($_GET);
echo "b\n";

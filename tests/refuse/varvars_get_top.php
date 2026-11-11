<?php
echo "a\n";
${'_GET'} = 'shadow'; // refused here
var_dump($_GET);
echo "b\n";

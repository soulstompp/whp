<?php
echo "before\n";
include_once 'inc/d_class_redeclare_inc_twice_ok.inc';
echo "middle\n";
include_once 'inc/d_class_redeclare_inc_twice_ok.inc';
echo "after\n";

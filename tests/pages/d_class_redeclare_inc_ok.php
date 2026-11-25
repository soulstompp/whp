<?php
echo "before\n";
include 'inc/d_class_redeclare_inc_ok.inc';
echo "middle\n";
class B
{
}
echo "after\n";

<?php
echo "before\n";
class A extends Missing {} // refused here
echo "after\n";

<?php
echo "a\n";
unset(${"this"}); // refused here
echo "b\n";

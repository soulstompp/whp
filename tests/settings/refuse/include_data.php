<?php
echo "before\n";
include "data://text/plain,<?php echo 1;"; // refused here
echo "after\n";

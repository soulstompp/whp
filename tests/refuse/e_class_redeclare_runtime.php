<?php
function mk() { class H8 {} } // refused here
mk();
echo "once\n";
mk();
echo "never\n";

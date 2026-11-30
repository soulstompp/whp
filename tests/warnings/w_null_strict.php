<?php
declare(strict_types=1);
try { strlen(null); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { abs(null); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "end\n";

"""Check built Hall Pass client artifacts without reading any credential stores."""
import argparse
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'website/server'))
from delivery import DeliveryError, check_mac, check_site

parser = argparse.ArgumentParser(description=__doc__)
group = parser.add_mutually_exclusive_group(required=True)
group.add_argument('--mac', type=Path, help='Hall Pass.app bundle')
group.add_argument('--web', type=Path, help='website directory after running sync.sh')
args = parser.parse_args()
try:
    if args.mac:
        print(f'Delivery checks passed for {check_mac(args.mac)} Mac files')
    else:
        print(f'Delivery checks passed for public assets and {len(check_site(args.web))} private entries')
except DeliveryError as error:
    sys.exit(str(error))

import os
import sys

import gi

gi.require_version("Gtk", "3.0")
from gi.repository import Gtk


def main():
    dialog = Gtk.FileChooserDialog(
        title="Select image",
        action=Gtk.FileChooserAction.OPEN,
        buttons=(
            Gtk.STOCK_CANCEL,
            Gtk.ResponseType.CANCEL,
            Gtk.STOCK_OPEN,
            Gtk.ResponseType.OK,
        ),
    )
    dialog.set_default_response(Gtk.ResponseType.OK)
    dialog.set_default_size(800, 500)

    images = Gtk.FileFilter()
    images.set_name("Images")
    for pattern in ("*.png", "*.jpg", "*.jpeg", "*.webp", "*.gif"):
        images.add_pattern(pattern)
    dialog.add_filter(images)

    all_files = Gtk.FileFilter()
    all_files.set_name("All files")
    all_files.add_pattern("*")
    dialog.add_filter(all_files)

    for folder in ("Pictures", "Desktop", "Downloads"):
        path = os.path.expanduser(f"~/{folder}")
        if os.path.isdir(path):
            dialog.set_current_folder(path)
            break

    response = dialog.run()
    if response == Gtk.ResponseType.OK:
        print(dialog.get_filename())
        return 0
    return 3


if __name__ == "__main__":
    sys.exit(main())
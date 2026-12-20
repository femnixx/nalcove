notch_ui_sources = files(
  'core/application_identity.cpp',
  'core/resource_paths.cpp',
  'ui/palette.cpp',
  'ui/style.cpp',
  'ui/glyph_registry.cpp',
  'ui/controls/box.cpp',
  'ui/controls/label.cpp',
  'ui/controls/button.cpp',
  'ui/controls/slider.cpp',
)

notch_ui_include_dirs = include_directories(
  '.', 'core', 'ui', 'ui/controls', 'render', 'wayland', 'util'
)

notch_ui_dep = declare_dependency(
  sources: notch_ui_sources,
  include_directories: notch_ui_include_dirs,
  dependencies: [
    wayland_client_dep, egl_dep, glesv2_dep, glib_dep,
    pango_dep, cairo_dep, spdlog_dep, nlohmann_json_dep,
    dependency('wayland-egl'), dependency('pangocairo'),
    dependency('gio-2.0')
  ],
)

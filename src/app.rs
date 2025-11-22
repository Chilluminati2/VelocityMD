use egui::{CentralPanel, Context, SidePanel, TopBottomPanel, RichText, Color32, Stroke, Rounding, Vec2, Rgba, epaint::Shadow};
use crate::markdown::render_markdown;
use crate::file_ops::{FileState, open_file, save_file, save_file_as};

pub struct VelocityMD {
    content: String,
    file_state: FileState,
    show_preview: bool,
    dark_mode: bool,
    preview_html: String,
    needs_preview_update: bool,
    show_tutorial: bool,
}

impl VelocityMD {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            content: String::from("# Welcome to VelocityMD! ⚡\n\nVelocityMD is a fast, beautiful markdown editor built with Rust.\n\n## Quick Start Tutorial\n\n### 1. Writing Markdown\nMarkdown is a simple way to format text. Here are some examples:\n\n**Bold Text**: Use `**text**` or `__text__`  \n*Italic Text*: Use `*text*` or `_text_`  \n~~Strikethrough~~: Use `~~text~~`\n\n### 2. Headers\nCreate headers with `#` symbols:\n```\n# H1 Header\n## H2 Header\n### H3 Header\n```\n\n### 3. Lists\n**Bullet Lists:**\n- Item 1\n- Item 2\n  - Nested item\n\n**Numbered Lists:**\n1. First item\n2. Second item\n3. Third item\n\n### 4. Links and Images\n[Link Text](https://example.com)  \n![Image Alt Text](image-url.jpg)\n\n### 5. Code\nInline code: `const x = 42;`\n\nCode blocks:\n```rust\nfn main() {\n    println!(\"Hello, VelocityMD!\");\n}\n```\n\n### 6. Blockquotes\n> This is a blockquote\n> It can span multiple lines\n\n### 7. Tables\n| Header 1 | Header 2 | Header 3 |\n|----------|----------|----------|\n| Cell 1   | Cell 2   | Cell 3   |\n| Cell 4   | Cell 5   | Cell 6   |\n\n---\n\n## Toolbar Guide\n\n- **📄 New**: Create a new document\n- **📁 Open**: Open an existing .md file\n- **💾 Save**: Save your current document\n- **𝐁 Bold**: Insert bold text\n- **𝘐 Italic**: Insert italic text\n- **# Header**: Insert a header\n- **🔗 Link**: Insert a link\n- **🖼 Image**: Insert an image\n- **`Code`**: Insert inline code\n- **👁 Preview**: Toggle live preview panel\n- **🌙/☀**: Switch between dark and light themes\n\n---\n\n## Tips\n\n✨ **Live Preview**: The right panel shows your rendered markdown in real-time  \n⚡ **Fast Editing**: Changes appear instantly as you type  \n🎨 **Themes**: Toggle between dark and light modes  \n💾 **Auto-Tracking**: Unsaved changes are marked with a ●  \n\n---\n\n**Now delete this tutorial and start writing your own markdown!**\n"),
            file_state: FileState::default(),
            show_preview: true,
            dark_mode: true,
            preview_html: String::new(),
            needs_preview_update: true,
            show_tutorial: true,
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            
            // File operations with styled buttons
            if ui.add(egui::Button::new(RichText::new("📄 New").size(13.0)).min_size(Vec2::new(70.0, 28.0))).on_hover_text("Create a new markdown document").clicked() {
                if self.file_state.has_unsaved_changes {
                    // TODO: Add confirmation dialog
                }
                self.content.clear();
                self.file_state = FileState::default();
                self.needs_preview_update = true;
            }

            if ui.add(egui::Button::new(RichText::new("📁 Open").size(13.0)).min_size(Vec2::new(70.0, 28.0))).on_hover_text("Open an existing markdown file").clicked() {
                if let Some((path, content)) = open_file() {
                    self.content = content;
                    self.file_state.current_file = Some(path);
                    self.file_state.has_unsaved_changes = false;
                    self.needs_preview_update = true;
                }
            }

            if ui.add(egui::Button::new(RichText::new("💾 Save").size(13.0)).min_size(Vec2::new(70.0, 28.0))).on_hover_text("Save current document").clicked() {
                if let Some(path) = &self.file_state.current_file.clone() {
                    save_file(path, &self.content);
                    self.file_state.has_unsaved_changes = false;
                } else {
                    if let Some(path) = save_file_as(&self.content) {
                        self.file_state.current_file = Some(path);
                        self.file_state.has_unsaved_changes = false;
                    }
                }
            }

            if ui.add(egui::Button::new(RichText::new("💾 Save As").size(13.0)).min_size(Vec2::new(85.0, 28.0))).on_hover_text("Save as a new file").clicked() {
                if let Some(path) = save_file_as(&self.content) {
                    self.file_state.current_file = Some(path);
                    self.file_state.has_unsaved_changes = false;
                }
            }

            ui.separator();

            // Formatting buttons
            if ui.add(egui::Button::new(RichText::new("𝐁 Bold").size(13.0)).min_size(Vec2::new(65.0, 28.0))).on_hover_text("Insert bold text (**text**)").clicked() {
                self.insert_markdown("**", "**");
            }
            if ui.add(egui::Button::new(RichText::new("𝘐 Italic").size(13.0)).min_size(Vec2::new(65.0, 28.0))).on_hover_text("Insert italic text (*text*)").clicked() {
                self.insert_markdown("*", "*");
            }
            if ui.add(egui::Button::new(RichText::new("# Header").size(13.0)).min_size(Vec2::new(75.0, 28.0))).on_hover_text("Insert a heading (## text)").clicked() {
                self.insert_markdown("## ", "");
            }
            if ui.add(egui::Button::new(RichText::new("• List").size(13.0)).min_size(Vec2::new(60.0, 28.0))).on_hover_text("Insert a list item (- item)").clicked() {
                self.insert_markdown("- ", "");
            }
            if ui.add(egui::Button::new(RichText::new("🔗 Link").size(13.0)).min_size(Vec2::new(60.0, 28.0))).on_hover_text("Insert a link ([text](url))").clicked() {
                self.insert_markdown("[", "](url)");
            }
            if ui.add(egui::Button::new(RichText::new("🖼 Image").size(13.0)).min_size(Vec2::new(70.0, 28.0))).on_hover_text("Insert an image (![alt](url))").clicked() {
                self.insert_markdown("![alt](", ")");
            }
            if ui.add(egui::Button::new(RichText::new("`Code`").size(13.0)).min_size(Vec2::new(65.0, 28.0))).on_hover_text("Insert inline code (`code`)").clicked() {
                self.insert_markdown("`", "`");
            }

            ui.separator();

            // View options
            let preview_text = if self.show_preview { "👁 Hide Preview" } else { "👁 Show Preview" };
            if ui.add(egui::Button::new(RichText::new(preview_text).size(13.0)).min_size(Vec2::new(120.0, 28.0))).on_hover_text("Toggle the preview panel").clicked() {
                self.show_preview = !self.show_preview;
            }

            let theme_text = if self.dark_mode { "☀ Light" } else { "🌙 Dark" };
            if ui.add(egui::Button::new(RichText::new(theme_text).size(13.0)).min_size(Vec2::new(80.0, 28.0))).on_hover_text("Switch between dark and light themes").clicked() {
                self.dark_mode = !self.dark_mode;
                self.apply_theme(ui.ctx());
            }
        });
    }

    fn insert_markdown(&mut self, before: &str, after: &str) {
        self.content.push_str(before);
        self.content.push_str(after);
        self.file_state.has_unsaved_changes = true;
        self.needs_preview_update = true;
    }

    fn apply_theme(&self, ctx: &Context) {
        let mut visuals = if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        
        if self.dark_mode {
            // Premium dark theme with purple/blue accents
            visuals.window_fill = Color32::from_rgb(18, 18, 24); // Deep dark background
            visuals.panel_fill = Color32::from_rgba_premultiplied(25, 25, 35, 240); // Slightly lighter panels with transparency
            visuals.extreme_bg_color = Color32::from_rgb(12, 12, 18); // Darker for contrast
            
            // Purple/blue accent colors
            visuals.widgets.inactive.bg_fill = Color32::from_rgb(40, 40, 55);
            visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(35, 35, 50);
            visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(100, 80, 200));
            
            visuals.widgets.hovered.bg_fill = Color32::from_rgb(80, 60, 150);
            visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(70, 50, 140);
            visuals.widgets.hovered.bg_stroke = Stroke::new(1.5, Color32::from_rgb(140, 100, 255));
            
            visuals.widgets.active.bg_fill = Color32::from_rgb(100, 70, 180);
            visuals.widgets.active.weak_bg_fill = Color32::from_rgb(90, 60, 170);
            visuals.widgets.active.bg_stroke = Stroke::new(2.0, Color32::from_rgb(160, 120, 255));
            
            // Text colors
            visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(200, 200, 220));
            visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::from_rgb(230, 230, 255));
            visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::from_rgb(255, 255, 255));
            
            // Selection color - bright purple
            visuals.selection.bg_fill = Color32::from_rgba_premultiplied(120, 80, 200, 120);
            visuals.selection.stroke = Stroke::new(1.0, Color32::from_rgb(160, 120, 255));
            
            // Hyperlink color - cyan/blue
            visuals.hyperlink_color = Color32::from_rgb(100, 200, 255);
            
            // Window styling
            visuals.window_rounding = Rounding::same(12.0);
            visuals.window_shadow = Shadow {
                offset: Vec2::new(0.0, 8.0),
                blur: 24.0,
                spread: 0.0,
                color: Color32::from_rgba_premultiplied(0, 0, 0, 100),
            };
            
            visuals.menu_rounding = Rounding::same(8.0);
            visuals.clip_rect_margin = 3.0;
        } else {
            // Premium light theme with purple/blue accents
            visuals.window_fill = Color32::from_rgb(245, 245, 250);
            visuals.panel_fill = Color32::from_rgba_premultiplied(255, 255, 255, 245);
            
            visuals.widgets.inactive.bg_fill = Color32::from_rgb(230, 230, 240);
            visuals.widgets.hovered.bg_fill = Color32::from_rgb(200, 180, 255);
            visuals.widgets.active.bg_fill = Color32::from_rgb(180, 160, 255);
            
            visuals.selection.bg_fill = Color32::from_rgba_premultiplied(150, 120, 255, 80);
            visuals.hyperlink_color = Color32::from_rgb(80, 120, 200);
            
            visuals.window_rounding = Rounding::same(12.0);
            visuals.menu_rounding = Rounding::same(8.0);
        }
        
        ctx.set_visuals(visuals);
    }

    fn update_preview(&mut self) {
        if self.needs_preview_update {
            self.preview_html = render_markdown(&self.content);
            self.needs_preview_update = false;
        }
    }
    
    fn show_tutorial_dialog(&mut self, ctx: &Context) {
        if self.show_tutorial {
            egui::Window::new("🎓 Welcome to VelocityMD!")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.set_min_width(500.0);
                    
                    ui.heading(RichText::new("Quick Tutorial").color(Color32::from_rgb(160, 120, 255)).size(20.0));
                    ui.add_space(10.0);
                    
                    ui.label(RichText::new("Welcome to VelocityMD - A fast markdown editor!").size(14.0));
                    ui.add_space(8.0);
                    
                    ui.separator();
                    ui.add_space(8.0);
                    
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("✏️").size(20.0));
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Editor Panel (Left)").strong());
                            ui.label("Type your markdown here. Changes appear instantly!");
                        });
                    });
                    ui.add_space(6.0);
                    
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("👁️").size(20.0));
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Preview Panel (Right)").strong());
                            ui.label("See your rendered markdown in real-time!");
                        });
                    });
                    ui.add_space(6.0);
                    
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("🎨").size(20.0));
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Toolbar Buttons").strong());
                            ui.label("Quick formatting: Bold, Italic, Headers, Links, and more!");
                        });
                    });
                    ui.add_space(6.0);
                    
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("💾").size(20.0));
                        ui.vertical(|ui| {
                            ui.label(RichText::new("File Operations").strong());
                            ui.label("Use New, Open, Save, and Save As to manage your files.");
                        });
                    });
                    ui.add_space(6.0);
                    
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("🌙").size(20.0));
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Theme Toggle").strong());
                            ui.label("Switch between dark and light modes anytime!");
                        });
                    });
                    
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(8.0);
                    
                    ui.label(RichText::new("💡 Tip: The editor already has a full markdown tutorial loaded!").color(Color32::from_rgb(100, 200, 255)));
                    ui.label(RichText::new("Read through it to learn all the markdown syntax.").color(Color32::from_rgb(100, 200, 255)));
                    
                    ui.add_space(12.0);
                    
                    ui.horizontal(|ui| {
                        ui.add_space(ui.available_width() - 100.0);
                        if ui.add(egui::Button::new(RichText::new("Got it!").size(14.0)).min_size(Vec2::new(100.0, 32.0))).clicked() {
                            self.show_tutorial = false;
                        }
                    });
                });
        }
    }
}

impl eframe::App for VelocityMD {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.apply_theme(ctx);
        
        // Show tutorial dialog on first launch
        self.show_tutorial_dialog(ctx);

        // Top toolbar
        TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.add_space(4.0);
            self.toolbar(ui);
            ui.add_space(4.0);
        });

        // Status bar
        TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let status = if let Some(path) = &self.file_state.current_file {
                    format!("📄 {} {}", 
                        path.display(),
                        if self.file_state.has_unsaved_changes { "●" } else { "" }
                    )
                } else {
                    format!("📄 Untitled {}", 
                        if self.file_state.has_unsaved_changes { "●" } else { "" }
                    )
                };
                ui.label(status);
                
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{} chars, {} lines", 
                        self.content.len(), 
                        self.content.lines().count()
                    ));
                });
            });
        });

        // Main content area
        if self.show_preview {
            // Split view: Editor on left, preview on right
            SidePanel::left("editor_panel")
                .resizable(true)
                .default_width(ctx.screen_rect().width() / 2.0)
                .show(ctx, |ui| {
                    ui.add_space(8.0);
                    ui.heading(RichText::new("✏️ Editor").color(Color32::from_rgb(160, 120, 255)).size(18.0));
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(4.0);
                    
                    egui::ScrollArea::vertical()
                        .id_source("editor_scroll")
                        .show(ui, |ui| {
                            let response = ui.add(
                                egui::TextEdit::multiline(&mut self.content)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(30)
                            );
                            
                            if response.changed() {
                                self.file_state.has_unsaved_changes = true;
                                self.needs_preview_update = true;
                            }
                        });
                });

            CentralPanel::default().show(ctx, |ui| {
                ui.add_space(8.0);
                ui.heading(RichText::new("👁️ Preview").color(Color32::from_rgb(100, 200, 255)).size(18.0));
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);
                
                self.update_preview();
                
                egui::ScrollArea::vertical()
                    .id_source("preview_scroll")
                    .show(ui, |ui| {
                        render_markdown_ui(ui, &self.preview_html);
                    });
            });
        } else {
            // Full-width editor
            CentralPanel::default().show(ctx, |ui| {
                ui.add_space(8.0);
                ui.heading(RichText::new("✏️ Editor").color(Color32::from_rgb(160, 120, 255)).size(18.0));
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);
                
                egui::ScrollArea::vertical()
                    .id_source("editor_scroll_full")
                    .show(ui, |ui| {
                        let response = ui.add(
                            egui::TextEdit::multiline(&mut self.content)
                                .font(egui::TextStyle::Monospace)
                                .desired_width(f32::INFINITY)
                                .desired_rows(35)
                        );
                        
                        if response.changed() {
                            self.file_state.has_unsaved_changes = true;
                            self.needs_preview_update = true;
                        }
                    });
            });
        }

        // Request repaint for smooth experience
        ctx.request_repaint();
    }
}

fn render_markdown_ui(ui: &mut egui::Ui, html: &str) {
    // Process HTML line by line
    for line in html.lines() {
        let trimmed = line.trim();
        
        if trimmed.is_empty() {
            ui.add_space(4.0);
            continue;
        }
        
        // Skip structural tags
        if trimmed == "<ul>" || trimmed == "</ul>" || 
           trimmed == "<ol>" || trimmed == "</ol>" ||
           trimmed == "<table>" || trimmed == "</table>" ||
           trimmed == "<thead>" || trimmed == "</thead>" ||
           trimmed == "<tbody>" || trimmed == "</tbody>" ||
           trimmed == "<tr>" || trimmed == "</tr>" ||
           trimmed == "<blockquote>" || trimmed == "</blockquote>" {
            ui.add_space(2.0);
            continue;
        }
        
        // Headers
        if trimmed.starts_with("<h1>") {
            let text = strip_html_tags(trimmed);
            ui.heading(RichText::new(text).size(32.0).color(Color32::from_rgb(160, 120, 255)));
            ui.add_space(8.0);
        } else if trimmed.starts_with("<h2>") {
            let text = strip_html_tags(trimmed);
            ui.heading(RichText::new(text).size(24.0).color(Color32::from_rgb(140, 100, 240)));
            ui.add_space(6.0);
        } else if trimmed.starts_with("<h3>") {
            let text = strip_html_tags(trimmed);
            ui.heading(RichText::new(text).size(20.0).color(Color32::from_rgb(120, 90, 220)));
            ui.add_space(4.0);
        } else if trimmed.starts_with("<h4>") {
            let text = strip_html_tags(trimmed);
            ui.heading(RichText::new(text).size(18.0).color(Color32::from_rgb(100, 80, 200)));
            ui.add_space(4.0);
        }
        // Horizontal rules
        else if trimmed.starts_with("<hr") {
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
        }
        // Code blocks
        else if trimmed.starts_with("<pre><code") {
            ui.add_space(4.0);
            continue; // Will process code lines below
        }
        else if trimmed == "</code></pre>" {
            ui.add_space(4.0);
        }
        else if trimmed.contains("<code>") && !trimmed.starts_with("<p>") {
            // Code block line
            let text = strip_html_tags(trimmed);
            if !text.is_empty() {
                ui.visuals_mut().code_bg_color = Color32::from_rgb(35, 35, 50);
                ui.code(text);
            }
        }
        // Paragraphs and list items
        else if trimmed.starts_with("<p>") || trimmed.starts_with("<li>") {
            let is_list = trimmed.starts_with("<li>");
            
            ui.horizontal_wrapped(|ui| {
                if is_list {
                    ui.label(RichText::new("  •").color(Color32::from_rgb(120, 100, 255)).size(16.0));
                }
                
                // Parse and render with formatting
                render_formatted_text(ui, trimmed);
            });
            
            if !is_list {
                ui.add_space(6.0);
            }
        }
        // Table cells
        else if trimmed.starts_with("<th>") || trimmed.starts_with("<td>") {
            let text = strip_html_tags(trimmed);
            ui.label(text);
        }
        // Plain text or other content
        else if !trimmed.starts_with("<") || trimmed.contains(">") {
            render_formatted_text(ui, trimmed);
        }
    }
}

fn render_formatted_text(ui: &mut egui::Ui, html: &str) {
    let mut current_pos = 0;
    let html_bytes = html.as_bytes();
    
    while current_pos < html_bytes.len() {
        // Find next tag
        if let Some(tag_start) = html[current_pos..].find('<') {
            let absolute_start = current_pos + tag_start;
            
            // Render text before tag
            if tag_start > 0 {
                let text = &html[current_pos..absolute_start];
                if !text.trim().is_empty() {
                    ui.label(RichText::new(text).size(14.0));
                }
            }
            
            // Find end of tag
            if let Some(tag_end_rel) = html[absolute_start..].find('>') {
                let tag_end = absolute_start + tag_end_rel + 1;
                let tag = &html[absolute_start..tag_end];
                
                // Get content between this tag and its closing tag
                if tag == "<strong>" {
                    if let Some(close) = html[tag_end..].find("</strong>") {
                        let content = &html[tag_end..tag_end + close];
                        ui.label(RichText::new(content).strong().size(14.0).color(Color32::from_rgb(220, 220, 255)));
                        current_pos = tag_end + close + 9; // Skip </strong>
                        continue;
                    }
                } else if tag == "<em>" {
                    if let Some(close) = html[tag_end..].find("</em>") {
                        let content = &html[tag_end..tag_end + close];
                        ui.label(RichText::new(content).italics().size(14.0));
                        current_pos = tag_end + close + 5; // Skip </em>
                        continue;
                    }
                } else if tag == "<code>" {
                    if let Some(close) = html[tag_end..].find("</code>") {
                        let content = &html[tag_end..tag_end + close];
                        ui.code(content);
                        current_pos = tag_end + close + 7; // Skip </code>
                        continue;
                    }
                } else if tag == "<del>" {
                    if let Some(close) = html[tag_end..].find("</del>") {
                        let content = &html[tag_end..tag_end + close];
                        ui.label(RichText::new(content).strikethrough().size(14.0));
                        current_pos = tag_end + close + 6; // Skip </del>
                        continue;
                    }
                } else if tag.starts_with("<a ") {
                    if let Some(close) = html[tag_end..].find("</a>") {
                        let content = &html[tag_end..tag_end + close];
                        ui.hyperlink(content);
                        current_pos = tag_end + close + 4; // Skip </a>
                        continue;
                    }
                } else if tag == "<br />" || tag == "<br>" {
                    // Line break - just skip it, egui handles wrapping
                    current_pos = tag_end;
                    continue;
                } else if tag.starts_with("</") {
                    // Closing tag, skip it
                    current_pos = tag_end;
                    continue;
                }
                
                // Unknown or self-closing tag, skip it
                current_pos = tag_end;
            } else {
                // Malformed HTML, just move forward
                current_pos = absolute_start + 1;
            }
        } else {
            // No more tags, render remaining text
            let remaining = &html[current_pos..];
            if !remaining.trim().is_empty() {
                ui.label(RichText::new(remaining).size(14.0));
            }
            break;
        }
    }
}

fn strip_html_tags(html: &str) -> String {
    let mut result = String::new();
    let mut in_tag = false;
    
    for ch in html.chars() {
        if ch == '<' {
            in_tag = true;
        } else if ch == '>' {
            in_tag = false;
        } else if !in_tag {
            result.push(ch);
        }
    }
    
    result
}

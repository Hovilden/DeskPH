package com.lolmy.streamdeck;

public class Tile {
    public final String id;
    public final String type;
    public final String label;
    public final String icon;
    public final int span;
    public final boolean visible;

    public Tile(String id, String type, String label, String icon, int span, boolean visible) {
        this.id = id;
        this.type = type;
        this.label = label;
        this.icon = icon;
        this.span = span;
        this.visible = visible;
    }
}

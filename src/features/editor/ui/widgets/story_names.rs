use super::super::super::data::models::StoryKind;
use super::super::super::data::services::Line;
use crate::core::l10n::YuragiTexts;

pub const fn story_name(kind: StoryKind, texts: &YuragiTexts) -> &'static str {
    match kind {
        StoryKind::Bubble => texts.stories_kind_bubble,
        StoryKind::Insertion => texts.stories_kind_insertion,
        StoryKind::Selection => texts.stories_kind_selection,
        StoryKind::Merge => texts.stories_kind_merge,
        StoryKind::Quick => texts.stories_kind_quick,
        StoryKind::Linear => texts.stories_kind_linear,
        StoryKind::Binary => texts.stories_kind_binary,
        StoryKind::Stack => texts.stories_kind_stack,
        StoryKind::Queue => texts.stories_kind_queue,
        StoryKind::List => texts.stories_kind_list,
        StoryKind::Hash => texts.stories_kind_hash,
        StoryKind::Heap => texts.stories_kind_heap,
        StoryKind::Tree => texts.stories_kind_tree,
        StoryKind::Breadth => texts.stories_kind_breadth,
        StoryKind::Depth => texts.stories_kind_depth,
        StoryKind::Shortest => texts.stories_kind_shortest,
        StoryKind::Calls => texts.stories_kind_calls,
        StoryKind::Pointers => texts.stories_kind_pointers,
        StoryKind::Network => texts.stories_kind_network,
        StoryKind::Cache => texts.stories_kind_cache,
        StoryKind::Threads => texts.stories_kind_threads,
    }
}

/// What a story is about, before its first step.
const fn start(kind: StoryKind, texts: &YuragiTexts) -> &'static str {
    match kind {
        StoryKind::Bubble
        | StoryKind::Insertion
        | StoryKind::Selection
        | StoryKind::Merge
        | StoryKind::Quick => texts.stories_start_order,
        StoryKind::Linear | StoryKind::Binary => texts.stories_start_find,
        StoryKind::Stack => texts.stories_start_stack,
        StoryKind::Queue => texts.stories_start_queue,
        StoryKind::List => texts.stories_start_list,
        StoryKind::Hash => texts.stories_start_hash,
        StoryKind::Heap => texts.stories_start_heap,
        StoryKind::Tree => texts.stories_start_tree,
        StoryKind::Breadth => texts.stories_start_breadth,
        StoryKind::Depth => texts.stories_start_depth,
        StoryKind::Shortest => texts.stories_start_shortest,
        StoryKind::Calls => texts.stories_start_calls,
        StoryKind::Pointers => texts.stories_start_pointers,
        StoryKind::Network => texts.stories_start_network,
        StoryKind::Cache => texts.stories_start_cache,
        StoryKind::Threads => texts.stories_start_threads,
    }
}

/// What happens in a step.
pub fn line_words(line: &Line, kind: StoryKind, texts: &YuragiTexts) -> String {
    match line {
        Line::Start => start(kind, texts).to_owned(),
        Line::Compare(a, b) => texts.stories_line_compare(a, b),
        Line::Swap(a, b) => texts.stories_line_swap(a, b),
        Line::InPlace(a) => texts.stories_line_in_place(a),
        Line::Take(a) => texts.stories_line_take(a),
        Line::Shift(a) => texts.stories_line_shift(a),
        Line::PutIn(a) => texts.stories_line_put_in(a),
        Line::Least(a) => texts.stories_line_least(a),
        Line::Waits(a) => texts.stories_line_waits(a),
        Line::Smallest(a) => texts.stories_line_smallest(a),
        Line::Pivot(a) => texts.stories_line_pivot(a),
        Line::Split => texts.stories_line_split.to_owned(),
        Line::Sorted => texts.stories_line_sorted.to_owned(),
        Line::NotThis(a) => texts.stories_line_not_this(a),
        Line::GoRight(a) => texts.stories_line_go_right(a),
        Line::GoLeft(a) => texts.stories_line_go_left(a),
        Line::Found(a) => texts.stories_line_found(a),
        Line::NotFound(a) => texts.stories_line_not_found(a),
        Line::Push(a) => texts.stories_line_push(a),
        Line::Pop(a) => texts.stories_line_pop(a),
        Line::Enters(a) => texts.stories_line_enters(a),
        Line::Leaves(a) => texts.stories_line_leaves(a),
        Line::Follow(a) => texts.stories_line_follow(a),
        Line::NewNode(a) => texts.stories_line_new_node(a),
        Line::Joined(a) => texts.stories_line_joined(a),
        Line::Bucket(a, b) => texts.stories_line_bucket(a, b),
        Line::Collision(a, b) => texts.stories_line_collision(a, b),
        Line::Visit(a) => texts.stories_line_visit(a),
        Line::AllSeen => texts.stories_line_all_seen.to_owned(),
        Line::Better(a, b) => texts.stories_line_better(a, b),
        Line::Path(a) => texts.stories_line_path(a),
        Line::Call(a) => texts.stories_line_call(a),
        Line::Returns(a, b) => texts.stories_line_returns(a, b),
        Line::PointsTo(a) => texts.stories_line_points_to(a),
        Line::WritesThere(a) => texts.stories_line_writes_there(a),
        Line::CopyOf(a) => texts.stories_line_copy_of(a),
        Line::PacketGoes(a) => texts.stories_line_packet_goes(a),
        Line::PacketWaits(a) => texts.stories_line_packet_waits(a),
        Line::PacketsInOrder => texts.stories_line_packets_in_order.to_owned(),
        Line::Hit(a) => texts.stories_line_hit(a),
        Line::Miss(a) => texts.stories_line_miss(a),
        Line::PutOut(a, b) => texts.stories_line_put_out(a, b),
        Line::TakesLock(a) => texts.stories_line_takes_lock(a),
        Line::WaitsLock(a) => texts.stories_line_waits_lock(a),
        Line::WritesCount(a, b) => texts.stories_line_writes_count(a, b),
        Line::FreesLock(a) => texts.stories_line_frees_lock(a),
        Line::Empty => texts.stories_line_empty.to_owned(),
    }
}

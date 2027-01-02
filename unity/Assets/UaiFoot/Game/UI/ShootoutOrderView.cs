using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// Before the shootout the coach says who kicks and when: pick a name, then its place. No clock.
    /// </summary>
    public sealed class ShootoutOrderView
    {
        private readonly App app;
        private readonly IReadOnlyList<ShootoutTaker> suggested;
        private readonly List<ShootoutTaker> order;
        private readonly List<Button> rows = new List<Button>();
        private readonly Label message;
        private int picked = -1;

        public VisualElement Root { get; }
        public Button FirstFocus { get; }

        public ShootoutOrderView(App app, FriendlyMatch match, int side, Action<IReadOnlyList<int>> confirm)
        {
            this.app = app;
            suggested = match.ShootoutTakers();
            order = new List<ShootoutTaker>(suggested);

            Root = Ui.Element("order");
            var sheet = Resources.Load<StyleSheet>("UI/PenaltyStyle");
            if (sheet != null)
                Root.styleSheets.Add(sheet);

            var panel = Ui.Element("panel order-panel");
            panel.Add(Ui.Text("Ordem dos batedores", "n t72"));
            message = Ui.Text("", "bold t24");
            panel.Add(message);
            if (order.Count > match.OnPitch(1 - side).Count)
                panel.Add(Ui.Text("O adversário tem menos gente em campo: os últimos da lista não batem."));

            panel.Add(Ui.Element("order-head",
                Ui.Text("Vez", "order-place bold"), Ui.Text("Nº", "num bold"), Ui.Text("Pos", "pos bold"),
                Ui.Text("Jogador", "order-name bold"), Ui.Text("Pênalti", "order-col bold"),
                Ui.Text("Finalização", "order-col bold"), Ui.Text("Condição", "order-col bold")));

            var list = new ScrollView { horizontalScrollerVisibility = ScrollerVisibility.Hidden };
            list.AddToClassList("order-list");
            for (int i = 0; i < order.Count; i++)
            {
                int place = i;
                Button row = Ui.Button("", () => Choose(place), "pick plain");
                for (int column = 0; column < 7; column++)
                    row.Add(Ui.Text("", column == 0 ? "order-place bold" : column == 1 ? "num bold"
                        : column == 2 ? "pos bold" : column == 3 ? "order-name one-line" : "order-col bold"));
                rows.Add(row);
                list.Add(row);
            }
            panel.Add(list);

            Button auto = Ui.Button("Ordem automática", () =>
            {
                app.Play("clique");
                order.Clear();
                order.AddRange(suggested);
                picked = -1;
                Refresh();
            });
            auto.name = "shootout-auto";
            FirstFocus = Ui.Button("Bater os pênaltis", () =>
            {
                app.Play("clique");
                confirm(order.ConvertAll(t => t.PlayerId));
            }, "btn-primary");
            FirstFocus.name = "shootout-start";
            panel.Add(Ui.Element("row", auto, FirstFocus));
            Root.Add(panel);
            Refresh();
        }

        private void Choose(int place)
        {
            app.Play("clique");
            if (picked < 0)
            {
                picked = place;
            }
            else
            {
                ShootoutTaker moving = order[picked];
                order.RemoveAt(picked);
                order.Insert(place, moving);
                picked = -1;
            }
            Refresh();
        }

        /// <summary>Esc lets go of the picked name.</summary>
        public void Cancel()
        {
            picked = -1;
            Refresh();
        }

        public void Refuse(string reason)
        {
            message.text = reason;
            app.Play("erro");
        }

        // the rows stay and only their words change, so the focus never moves by itself
        private void Refresh()
        {
            message.text = picked < 0
                ? "Escolha um nome e depois o lugar dele. Sem pressa: não tem relógio."
                : $"Agora escolha o lugar de {Name(order[picked])}.";
            for (int i = 0; i < rows.Count; i++)
            {
                ShootoutTaker taker = order[i];
                string[] cells =
                {
                    (i + 1) + ".", app.Data.GetPlayer(taker.PlayerId).ShirtNumber.ToString(),
                    Ui.PositionName(taker.Position), Name(taker), taker.Ability.ToString(),
                    taker.Finishing.ToString(), taker.Condition.ToString(),
                };
                for (int column = 0; column < cells.Length; column++)
                    ((Label)rows[i][column]).text = cells[column];
                rows[i].EnableInClassList("pick-on", i == picked);
            }
        }

        private string Name(ShootoutTaker taker) => app.Data.GetPlayer(taker.PlayerId).Name;
    }
}

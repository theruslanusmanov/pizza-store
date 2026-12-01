import './App.css'
import {Link, Route, Routes} from "react-router";
import {Main} from "./components/main/Main.tsx";
import {Cart} from "./components/cart/Cart.tsx";

function App() {

    return (
        <>
            <header>
                <Link to="/">Pizzastore</Link>
                <Link to="/cart">Cart</Link>
            </header>
            <main>
                <Routes>
                    <Route path="/" element={<Main/>}/>
                    <Route path="/cart" element={<Cart/>}/>
                </Routes>
            </main>
        </>
    )
}

export default App

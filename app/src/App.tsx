import './App.css'
import {Link, Route, Routes} from "react-router";
import {Main} from "./components/main/Main.tsx";
import {Cart} from "./components/cart/Cart.tsx";

function App() {

    return (
        <>
            <header>
                <Link to="/" className="logo">Pizzastore</Link>
                <div className="location__button">
                    <div className="location">
                        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill-rule="evenodd" d="M16.277 19.69C18.76 17.266 21.6 14.497 21.6 9.6 21.6 4.298 17.4 0 12 0S2.4 4.298 2.4 9.6c0 4.898 2.84 7.667 5.324 10.09 1.208 1.177 2.332 2.273 3.004 3.492.261.472.733.818 1.272.818.54 0 1.012-.346 1.273-.818.672-1.22 1.796-2.315 3.004-3.493M12 13.2A3.6 3.6 0 1 0 12 6a3.6 3.6 0 0 0 0 7.2" clip-rule="evenodd"></path></svg>
                    </div>
                    <span>Choose your location</span>
                </div>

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
